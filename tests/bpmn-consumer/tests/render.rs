#![cfg(feature = "render")]

use diagrs::{
    graphics::{Color, ExportOptions, Font, Item, OccurrenceId, Paint, PathCommand, Point, Scene},
    inspection::{InspectionVersion::V2, InspectionView},
    png::Png,
    process::presentation::{PlacedProcess, ProcessView},
    process_pipeline,
    svg::Svg,
    Application, Block, RenderErrorKind, RenderOptions, SourceFile,
};
use diagrs_bpmn::{Bpmn, NOTATION};
use diagrs_process::{view::Occurrence, ProcessFamily};

const BRANCHING: &str = include_str!("../fixtures/branching.bpmn");
const TWO_PLANES: &str = include_str!("../fixtures/branching-two-planes.bpmn");
const NO_DI: &str = include_str!("../fixtures/branching-no-di.bpmn");

fn app() -> Application {
    let font = Font::new(
        include_bytes!("../../pipeline-consumer/fixtures/m3/font/GolosText.ttf").as_slice(),
    )
    .unwrap();
    let mut app = Application::new();
    app.register_frontend(NOTATION, Bpmn);
    app.register_pipeline(process_pipeline(font)).unwrap();
    app
}

fn analyze(app: &Application, source: &SourceFile) -> Block {
    let (mut blocks, diagnostics) = app.analyze_recovering(NOTATION, source).unwrap();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert_eq!(blocks.len(), 1);
    let block = blocks.pop().unwrap();
    assert!(block.diagnostics().is_empty(), "{:?}", block.diagnostics());
    block
}

fn group(item: &Item) -> (Point, &[Item]) {
    match &item.paint {
        Paint::Group {
            offset,
            items,
            clip: None,
        } => (*offset, items),
        other => panic!("Expected an unclipped group, got {other:?}"),
    }
}

fn scene_items(scene: &Scene) -> (Point, &[Item]) {
    assert_eq!(scene.items.len(), 1);
    group(&scene.items[0])
}

fn point(x: f64, y: f64) -> Point {
    Point { x, y }
}

#[test]
fn svg_and_decoded_png_preserve_authored_shapes_routes_labels_and_sources() {
    let app = app();
    let source = SourceFile::new("branching.bpmn", BRANCHING);
    let block = analyze(&app, &source);
    let rendered = app.render(&block, None, &Svg).unwrap();
    assert_eq!(rendered.artifact.media_type, "image/svg+xml");
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    assert!(svg.contains("d=\"M380 145 L380 100 L505 100 "));
    assert!(svg.contains("d=\"M380 195 L380 240 L505 240 "));
    for name in [
        "Reçu",
        "Réviser &amp; décider",
        "Approuvé ?",
        "Accepté",
        "Refusé",
        "Oui",
        "Non",
    ] {
        assert!(svg.contains(&format!("<title>{name}</title>")), "{name}");
    }

    let view = rendered.view::<ProcessView>().unwrap();
    let plane = view.plane().unwrap();
    assert_eq!(plane.id.as_deref(), Some("Intake_Plane"));
    assert_eq!(plane.diagram_id.as_deref(), Some("Intake_Diagram"));
    let model = block.model::<ProcessFamily>().unwrap();
    let (offset, scene_items) = scene_items(&rendered.scene);
    assert_eq!(
        offset,
        rendered.placement::<PlacedProcess>().unwrap().offset
    );
    assert_eq!(scene_items.len(), 9);
    for (index, (item, expected_id)) in scene_items
        .iter()
        .zip([
            "Start", "Review", "Decision", "Accepted", "Rejected", "Begin", "Evaluate", "Yes", "No",
        ])
        .enumerate()
    {
        let id = OccurrenceId(index);
        assert_eq!(item.occurrence, Some(id));
        let (_, paints) = group(item);
        assert!(paints.iter().all(|paint| paint.occurrence == Some(id)));
        let (di_id, reference, di_source, origin, label_bounds) = match view.occurrence(id).unwrap()
        {
            Occurrence::Shape(shape) => {
                let b = &shape.bounds;
                let Paint::Path { commands, .. } = &paints[0].paint else {
                    panic!("Missing shape");
                };
                let expected = match index {
                    0 => (100.0, 152.0, 36.0, 36.0, point(136.0, 170.0)),
                    1 => (185.0, 130.0, 120.0, 80.0, point(195.0, 130.0)),
                    2 => (355.0, 145.0, 50.0, 50.0, point(380.0, 145.0)),
                    3 => (505.0, 82.0, 36.0, 36.0, point(541.0, 100.0)),
                    4 => (505.0, 222.0, 36.0, 36.0, point(541.0, 240.0)),
                    _ => panic!("Unexpected shape"),
                };
                assert_eq!(
                    (b.x, b.y, b.width, b.height),
                    (expected.0, expected.1, expected.2, expected.3)
                );
                assert_eq!(commands[0], PathCommand::Move(expected.4));
                if index == 2 {
                    assert_eq!(shape.marker_visible, Some(true));
                    assert!(matches!(
                        paints[1].paint,
                        Paint::Path {
                            fill: Some(Color::BLACK),
                            ..
                        }
                    ));
                }
                (
                    shape.id.as_deref(),
                    &shape.node,
                    &shape.source,
                    &model.node(expected_id).unwrap().origin,
                    shape.label_bounds.as_ref(),
                )
            }
            Occurrence::Edge(edge) => {
                let expected: &[(f64, f64)] = match index {
                    5 => &[(136.0, 170.0), (185.0, 170.0)],
                    6 => &[(305.0, 170.0), (355.0, 170.0)],
                    7 => &[(380.0, 145.0), (380.0, 100.0), (505.0, 100.0)],
                    8 => &[(380.0, 195.0), (380.0, 240.0), (505.0, 240.0)],
                    _ => panic!("Unexpected edge"),
                };
                let points: Vec<_> = edge.waypoints.iter().map(|p| (p.x, p.y)).collect();
                assert_eq!(points, expected);
                let Paint::Path {
                    commands,
                    fill: None,
                    ..
                } = &paints[0].paint
                else {
                    panic!("Missing route");
                };
                let mut expected_commands =
                    vec![PathCommand::Move(point(expected[0].0, expected[0].1))];
                expected_commands.extend(
                    expected[1..]
                        .iter()
                        .map(|&(x, y)| PathCommand::Line(point(x, y))),
                );
                assert_eq!(*commands, expected_commands);
                let Paint::Path {
                    commands,
                    fill: Some(Color::BLACK),
                    ..
                } = &paints[1].paint
                else {
                    panic!("Missing arrowhead");
                };
                let &(x, y) = expected.last().unwrap();
                assert_eq!(commands[0], PathCommand::Move(point(x, y)));
                (
                    edge.id.as_deref(),
                    &edge.flow,
                    &edge.source,
                    &model.flow(expected_id).unwrap().origin,
                    edge.label_bounds.as_ref(),
                )
            }
        };
        assert_eq!(reference, expected_id);
        let expected_di_id = format!("{expected_id}_di");
        assert_eq!(di_id, Some(expected_di_id.as_str()));
        assert!(source
            .slice(di_source)
            .unwrap()
            .contains(&format!("id=\"{expected_di_id}\"")));
        assert_eq!(view.semantic_origin(id), Some(origin));
        assert!(source
            .slice(origin.location())
            .unwrap()
            .contains(&format!("id=\"{expected_id}\"")));
        if let Some(bounds) = label_bounds {
            let Paint::Text { origin, text, .. } = &paints.last().unwrap().paint else {
                panic!("Missing label");
            };
            assert!(
                (origin.x + text.size.width / 2.0 - (bounds.x + bounds.width / 2.0)).abs() < 1e-10
            );
            assert!(
                (origin.y + text.size.height / 2.0 - (bounds.y + bounds.height / 2.0)).abs()
                    < 1e-10
            );
            if index >= 7 {
                assert_eq!(
                    (bounds.x, bounds.y, bounds.width, bounds.height),
                    (424.0, if index == 7 { 82.0 } else { 222.0 }, 30.0, 14.0)
                );
            }
        }
    }

    let raster = app.render(&block, None, &Png::default()).unwrap();
    assert_eq!(raster.artifact.media_type, "image/png");
    let mut png = png::Decoder::new(std::io::Cursor::new(raster.artifact.bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; png.output_buffer_size().unwrap()];
    let info = png.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(
        (info.width, info.height),
        (
            rendered.scene.size.width.ceil() as u32,
            rendered.scene.size.height.ceil() as u32
        )
    );
    let dark_near = |x: f64, y: f64| {
        let x = (offset.x + x) as usize;
        let y = (offset.y + y) as usize;
        (y - 1..=y + 1).any(|row| {
            (x - 1..=x + 1).any(|column| {
                let i = (row * info.width as usize + column) * 4;
                pixels[i..i + 3].iter().all(|&channel| channel < 64) && pixels[i + 3] >= 100
            })
        })
    };
    for (x, y) in [
        (100.0, 170.0),
        (250.0, 130.0),
        (380.0, 170.0),
        (510.0, 228.0),
        (380.0, 120.0),
        (420.0, 100.0),
        (380.0, 220.0),
        (420.0, 240.0),
    ] {
        assert!(dark_near(x, y), "No painted feature at ({x}, {y})");
    }
}

#[test]
fn selects_diagram_or_plane_without_changing_model_and_reports_unknown_view() {
    let app = app();
    let source = SourceFile::new("branching-two-planes.bpmn", TWO_PLANES);
    let block = analyze(&app, &source);
    let svg = |view| {
        app.render_view(
            &block,
            view,
            RenderOptions::default(),
            &Svg,
            &ExportOptions::default(),
        )
        .unwrap()
    };
    let default = app.render(&block, None, &Svg).unwrap();
    assert_eq!(
        default.artifact.bytes,
        svg(Some("Intake_Diagram")).artifact.bytes
    );
    assert_eq!(
        default.artifact.bytes,
        svg(Some("Intake_Plane")).artifact.bytes
    );
    let alternate = svg(Some("Intake_Plane_Alternate"));
    assert_eq!(
        alternate.artifact.bytes,
        svg(Some("Intake_Diagram_Alternate")).artifact.bytes
    );
    assert!(alternate.scene.size.width > default.scene.size.width * 1.3);
    assert_eq!(alternate.scene.size.height, default.scene.size.height);
    let view = alternate.view::<ProcessView>().unwrap();
    assert_eq!(
        view.plane().unwrap().diagram_id.as_deref(),
        Some("Intake_Diagram_Alternate")
    );
    let start = OccurrenceId(0);
    let Occurrence::Shape(shape) = view.occurrence(start).unwrap() else {
        panic!("Expected start shape");
    };
    assert_eq!(shape.id.as_deref(), Some("Start_di_Alternate"));
    assert_eq!((shape.bounds.x, shape.bounds.y), (-225.0, 52.0));
    assert_eq!(
        view.semantic_origin(start),
        default
            .view::<ProcessView>()
            .unwrap()
            .semantic_origin(start)
    );
    let yes = OccurrenceId(7);
    let Occurrence::Edge(edge) = view.occurrence(yes).unwrap() else {
        panic!("Expected Yes edge");
    };
    assert_eq!(edge.id.as_deref(), Some("Yes_di_Alternate"));
    assert_eq!(
        view.semantic_origin(yes),
        default.view::<ProcessView>().unwrap().semantic_origin(yes)
    );

    let error = app
        .prepare_view(&block, Some("unknown"), RenderOptions::default())
        .err()
        .unwrap();
    let RenderErrorKind::View { message } = error.kind else {
        panic!("Expected view error");
    };
    assert!(message.contains("unknown") && message.contains("Intake_Diagram_Alternate"));
    assert_eq!(error.source, *block.source());
}

#[test]
fn missing_di_fails_rendering_and_leaves_process_available_for_inspection() {
    let app = app();
    let source = SourceFile::new("branching-no-di.bpmn", NO_DI);
    let block = analyze(&app, &source);
    let error = app.render(&block, None, &Svg).err().unwrap();
    let RenderErrorKind::View { message } = error.kind else {
        panic!("Expected view error");
    };
    assert!(message.contains("No authored diagram plane") && message.contains("BPMN DI"));
    assert_eq!(error.source, *block.source());
    assert_eq!(block.model::<ProcessFamily>().unwrap().flows().len(), 4);
    let inspection = app
        .inspect_versioned(NOTATION, &source, InspectionView::Model, V2)
        .unwrap();
    assert!(serde_json::to_string(&inspection)
        .unwrap()
        .contains("diagrs.process"));
}
