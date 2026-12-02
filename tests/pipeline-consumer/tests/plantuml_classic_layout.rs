#![cfg(feature = "classic-layout")]

use diagrs::{
    compound_uml_pipeline,
    graphics::{
        ExportOptions, Exporter, Font, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput,
        OccurrenceId as Id, Presenter,
    },
    plantuml,
    structural::{
        presentation::{
            uml::{CompoundFamily, CompoundPresenter, Diagram},
            MeasuredGraph, PlacedGraph, Side, StructuralPresenter, View,
        },
        uml::{class::Class, deployment::Deployment, use_case::UseCase},
        Direction,
    },
    structural_pipeline,
    svg::Svg,
    Application, Prepared, RenderErrorKind, RenderOptions, SourceFile,
};
use diagrs::{
    graphics::{Paint, PathCommand, Point, Rect, Scene},
    png::Png,
};

const CHECKOUT: &str = include_str!("../../plantuml-baseline/cases/m7p-use-case/input.puml");
const CLASSES: &str = include_str!("../fixtures/classic-layout/classes.puml");
const COMPONENTS: &str = include_str!("../fixtures/classic-layout/components.puml");
const NO_PORTS: &str = include_str!("../fixtures/classic-layout/components-without-ports.puml");
const DEPLOYMENT: &str = include_str!("../fixtures/classic-layout/deployment.puml");
const FLAT_CLASS: &str = include_str!("../fixtures/classic-layout/flat-class.puml");
const FLAT_COMPONENT: &str = include_str!("../fixtures/classic-layout/flat-component.puml");

fn font() -> Font {
    Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap()
}

fn app() -> Application {
    let font = font();
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    app.register_pipeline(structural_pipeline(font.clone()))
        .unwrap();
    app.register_uml_renderers(&font).unwrap();
    app
}

fn prepare(app: &Application, input: &str, engine: Option<&str>) -> Prepared {
    let source = SourceFile::new("classic.puml", input);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    app.prepare(
        &blocks[0],
        RenderOptions {
            engine,
            ..RenderOptions::default()
        },
    )
    .unwrap_or_else(|error| panic!("{error:?}"))
}

fn compound<F: CompoundFamily>(prepared: &Prepared) -> MeasuredGraph {
    let view = prepared.view::<Diagram<F::Object>>().unwrap();
    CompoundPresenter::<F>::new(font()).measure(view)
}

fn structural(prepared: &Prepared) -> MeasuredGraph {
    StructuralPresenter::new(font()).measure(prepared.view::<View>().unwrap())
}

fn placement(prepared: &Prepared) -> &PlacedGraph {
    prepared.placement::<PlacedGraph>().unwrap()
}

fn name(graph: &MeasuredGraph, id: Id) -> String {
    use diagrs::structural::presentation::LabelContent;
    graph
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap()
        .labels
        .iter()
        .find_map(|label| match &label.content {
            LabelContent::Text(text, _) => text.lines.first().map(|line| line.text.clone()),
            _ => None,
        })
        .unwrap()
}

fn hidden(graph: &MeasuredGraph, expected: Direction, endpoints: [&str; 2]) {
    let hidden = graph.edges.iter().find(|edge| edge.hidden).unwrap();
    assert_eq!(hidden.direction.as_ref().unwrap().value, expected);
    assert_eq!(
        [name(graph, hidden.from), name(graph, hidden.to)],
        endpoints
    );
}

#[test]
fn the_comparison_measures_authored_axes_ports_and_semantic_edges() {
    let app = app();
    let measured = compound::<Class>(&prepare(&app, CLASSES, None));
    assert_eq!(
        measured.orientation.as_ref().unwrap().value,
        Direction::Right
    );
    hidden(&measured, Direction::Right, ["Request", "Dispatch"]);
    assert_eq!(
        measured
            .nodes
            .iter()
            .filter(|node| node.parent.is_some())
            .count(),
        4
    );

    for input in [COMPONENTS, NO_PORTS] {
        let measured = structural(&prepare(&app, input, None));
        assert_eq!(
            measured.orientation.as_ref().unwrap().value,
            Direction::Right
        );
        hidden(&measured, Direction::Right, ["Gateway", "Archive"]);
        if input == COMPONENTS {
            assert_eq!(measured.ports.len(), 2);
            for (port, side) in measured.ports.iter().zip([Side::West, Side::East]) {
                assert_eq!(port.side.value, side);
                assert_eq!(name(&measured, port.owner), "Gateway");
                assert!(measured.edges.iter().any(|edge| edge.from == port.id));
                assert!(measured.edges.iter().any(|edge| edge.to == port.id));
            }
        } else {
            assert!(measured.ports.is_empty());
        }
    }

    let measured = compound::<Deployment>(&prepare(&app, DEPLOYMENT, None));
    hidden(&measured, Direction::Down, ["Agent", "Collector"]);

    let measured = compound::<UseCase>(&prepare(&app, CHECKOUT, None));
    let endpoints: Vec<_> = measured
        .edges
        .iter()
        .map(|edge| [name(&measured, edge.from), name(&measured, edge.to)])
        .collect();
    assert_eq!(
        endpoints,
        [
            ["Customer", "Pay"],
            ["Pay", "Verify card"],
            ["Send receipt", "Pay"],
        ]
    );
}

#[test]
fn default_and_authored_elk_use_the_same_scene() {
    let app = app();
    for input in [CHECKOUT, CLASSES, COMPONENTS, NO_PORTS, DEPLOYMENT] {
        let annotated = input.replacen("@startuml\n", "@startuml\n!pragma layout elk\n", 1);
        let ordinary = prepare(&app, input, None);
        let elk = prepare(&app, &annotated, None);
        assert_eq!(ordinary.engine, "elk");
        assert_eq!(elk.engine, "elk");
        assert!(placement(&ordinary).edge_curves.is_empty());
        assert!(placement(&elk).edge_curves.is_empty());
        let options = ExportOptions::default();
        assert_eq!(
            Svg.export(&ordinary.scene, &options).unwrap().bytes,
            Svg.export(&elk.scene, &options).unwrap().bytes
        );
    }

    let source = SourceFile::new(
        "classic.puml",
        CHECKOUT.replacen("@startuml\n", "@startuml\n!pragma layout unknown\n", 1),
    );
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let err = app
        .prepare(&blocks[0], RenderOptions::default())
        .err()
        .unwrap();
    assert!(
        matches!(err.kind, RenderErrorKind::MissingEngine { requested: Some(ref name) } if name == "unknown")
    );
    assert!(source
        .slice(&err.source)
        .unwrap()
        .contains("!pragma layout unknown"));
}

#[test]
fn flat_plantuml_uses_rust_graphviz_unless_explicitly_overridden() {
    let app = app();
    for input in [FLAT_CLASS, FLAT_COMPONENT] {
        let ordinary = prepare(&app, input, None);
        assert_eq!(ordinary.engine, "graphviz-rust");
        assert!(!placement(&ordinary).edge_curves.is_empty());
        let annotated = input.replacen("@startuml\n", "@startuml\n!pragma layout elk\n", 1);
        assert_eq!(prepare(&app, &annotated, None).engine, "elk");
        let overridden = prepare(&app, &annotated, Some("graphviz-rust"));
        let options = ExportOptions::default();
        assert_eq!(
            Svg.export(&ordinary.scene, &options).unwrap().bytes,
            Svg.export(&overridden.scene, &options).unwrap().bytes,
        );
    }

    let mut untagged = Application::new();
    untagged
        .register_pipeline(structural_pipeline(font()))
        .unwrap();
    let source = SourceFile::new("other-input", FLAT_COMPONENT);
    let block = app
        .analyze(plantuml::NOTATION, &source)
        .unwrap()
        .remove(0)
        .with_notation("other");
    assert_eq!(
        untagged
            .prepare(&block, RenderOptions::default())
            .unwrap()
            .engine,
        "elk"
    );
}

#[test]
fn automatic_profile_uses_elk_for_oversized_or_unsuitable_geometry() {
    let app = app();
    let chain = |nodes| {
        let mut input = String::from("@startuml\n");
        for id in 1..nodes {
            input.push_str(&format!("[C{}] --> [C{id}]\n", id - 1));
        }
        input.push_str("@enduml\n");
        input
    };
    assert_eq!(prepare(&app, &chain(12), None).engine, "graphviz-rust");
    let oversized = prepare(&app, &chain(13), None);
    assert_eq!(oversized.engine, "elk");
    assert!(oversized.warnings.is_empty());

    let cycle = "@startuml\n[A] --> [B]\n[B] --> [A]\n@enduml\n";
    let automatic = prepare(&app, cycle, None);
    assert_eq!(automatic.engine, "elk");
    let warning = automatic.automatic_fallback().unwrap();
    assert!(warning.message.contains("fell back to elk"));
    assert!(automatic.warnings.contains(warning));
    assert_eq!(
        prepare(&app, cycle, Some("graphviz-rust")).engine,
        "graphviz-rust"
    );
    assert_eq!(
        Svg.export(&automatic.scene, &ExportOptions::default())
            .unwrap()
            .bytes,
        Svg.export(
            &prepare(&app, cycle, Some("elk")).scene,
            &ExportOptions::default()
        )
        .unwrap()
        .bytes,
    );
}

#[test]
fn rust_graphviz_failure_falls_back_only_automatically() {
    struct Fails;
    impl LayoutEngine<MeasuredGraph, PlacedGraph> for Fails {
        fn place(
            &self,
            _: &MeasuredGraph,
            _: LayoutOptions,
        ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
            Err(LayoutIssue::new("injected layout failure"))
        }
    }
    let mut app = app();
    let mut pipeline = structural_pipeline(font());
    pipeline.register_engine("graphviz-rust", Fails);
    app.register_pipeline(pipeline).unwrap();
    let automatic = prepare(&app, FLAT_COMPONENT, None);
    assert_eq!(automatic.engine, "elk");
    assert!(automatic.warnings[0]
        .message
        .contains("injected layout failure"));
    let source = SourceFile::new(
        "failure.puml",
        FLAT_COMPONENT.replacen(
            "@startuml\n",
            "@startuml\n!pragma layout graphviz-rust\n",
            1,
        ),
    );
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let error = app
        .prepare(&blocks[0], RenderOptions::default())
        .err()
        .unwrap();
    assert_eq!(
        error.kind,
        RenderErrorKind::Layout {
            engine: "graphviz-rust".into(),
            message: "injected layout failure".into(),
        }
    );
    assert!(source
        .slice(&error.source)
        .unwrap()
        .contains("!pragma layout graphviz-rust"));
}

#[test]
fn incomplete_candidate_geometry_cannot_drop_labels_or_routes() {
    #[derive(Clone, Copy)]
    enum Omit {
        NodeLabel,
        SampledRoute,
    }

    impl LayoutEngine<MeasuredGraph, PlacedGraph> for Omit {
        fn place(
            &self,
            graph: &MeasuredGraph,
            options: LayoutOptions,
        ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
            let mut output = diagrs::graphviz::RustGraphviz.place(graph, options)?;
            match self {
                Self::NodeLabel => output
                    .placement
                    .nodes
                    .values_mut()
                    .next()
                    .unwrap()
                    .labels
                    .clear(),
                Self::SampledRoute => output
                    .placement
                    .edges
                    .values_mut()
                    .next()
                    .unwrap()
                    .route
                    .clear(),
            }
            Ok(output)
        }
    }

    let mut app = app();
    for incomplete in [Omit::NodeLabel, Omit::SampledRoute] {
        let mut pipeline = structural_pipeline(font());
        pipeline.register_engine("graphviz-rust", incomplete);
        app.register_pipeline(pipeline).unwrap();
        let automatic = prepare(&app, FLAT_COMPONENT, None);
        assert_eq!(automatic.engine, "elk");
        assert!(automatic.automatic_fallback().is_some());
    }
}

#[test]
fn automatic_placement_preserves_png_for_wide_styled_components() {
    use std::fmt::Write;

    let mut input = String::from(concat!(
        "@startuml\nleft to right direction\n<style>\ncomponentDiagram {\ncomponent {\n",
        "MinimumWidth 1385\nFontSize 60\n}\n}\n</style>\n",
    ));
    for (id, lines) in [15, 11, 16, 13, 16, 16, 20, 19, 23, 11, 24, 7]
        .into_iter()
        .enumerate()
    {
        let label = vec!["Line"; lines].join("\\n");
        writeln!(input, "component \"{label}\" as C{id}").unwrap();
    }
    for (from, to) in [(0, 4), (0, 6), (3, 8), (5, 10), (6, 8), (10, 11)] {
        writeln!(input, "C{from} --> C{to}").unwrap();
    }
    input.push_str("@enduml\n");

    let app = app();
    let export = Png::default();
    let options = ExportOptions::default();
    let forced = prepare(&app, &input, Some("graphviz-rust"));
    let error = export.export(&forced.scene, &options).err().unwrap();
    assert!(error.0.contains("raster limit"));
    let automatic = prepare(&app, &input, None);
    assert_eq!(automatic.engine, "elk");
    assert!(automatic.automatic_fallback().is_some());
    assert!(export.export(&automatic.scene, &options).is_ok());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
#[ignore = "requires a host Graphviz 13+ installation and plugins"]
fn native_graphviz_preserves_placement_and_exports_curves() {
    graphviz_preserves_placement_and_exports_curves("graphviz");
}

#[test]
fn rust_graphviz_preserves_placement_and_exports_curves() {
    graphviz_preserves_placement_and_exports_curves("graphviz-rust");
}

fn graphviz_preserves_placement_and_exports_curves(engine: &str) {
    let app = app();
    for (input, measure) in [
        (
            CHECKOUT,
            compound::<UseCase> as fn(&Prepared) -> MeasuredGraph,
        ),
        (CLASSES, compound::<Class>),
        (COMPONENTS, structural),
        (NO_PORTS, structural),
        (DEPLOYMENT, compound::<Deployment>),
    ] {
        let elk = prepare(&app, input, Some("elk"));
        let graph = measure(&elk);
        let annotated = input.replacen("@startuml\n", "@startuml\n!pragma layout elk\n", 1);
        let dot = prepare(&app, &annotated, Some(engine));
        assert_eq!(dot.engine, engine);
        let authored = input.replacen(
            "@startuml\n",
            &format!("@startuml\n!pragma layout {engine}\n"),
            1,
        );
        assert_eq!(prepare(&app, &authored, None).engine, engine);

        for prepared in [&elk, &dot] {
            let placed = placement(prepared);
            for node in &graph.nodes {
                let bounds = placed.nodes[&node.id].bounds;
                if let Some(parent) = node.parent {
                    let group = placed.nodes[&parent].bounds;
                    assert!(contains(group, bounds.origin));
                    assert!(contains(
                        group,
                        bounds.origin.offset(Point {
                            x: bounds.size.width,
                            y: bounds.size.height
                        })
                    ));
                }
            }
            for port in &graph.ports {
                let anchor = placed.ports[&port.id].anchor;
                let owner = placed.nodes[&port.owner].bounds;
                let expected_x = match port.side.value {
                    Side::West => owner.origin.x,
                    Side::East => owner.origin.x + owner.size.width,
                    _ => unreachable!(),
                };
                assert!((anchor.x - expected_x).abs() < 1e-5);
                assert!(contains(owner, anchor));
            }
            for edge in &graph.edges {
                if edge.hidden {
                    assert!(!placed.edges.contains_key(&edge.id));
                    let from = placed.nodes[&edge.from].bounds.origin;
                    let to = placed.nodes[&edge.to].bounds.origin;
                    match edge.direction.as_ref().unwrap().value {
                        Direction::Right => assert!(to.x > from.x),
                        Direction::Down => assert!(to.y > from.y),
                        direction => panic!("unexpected fixture constraint {direction:?}"),
                    }
                    continue;
                }
                let route = &placed.edges[&edge.id].route;
                for (id, point) in [(edge.from, route[0]), (edge.to, *route.last().unwrap())] {
                    if let Some(port) = placed.ports.get(&id) {
                        assert_eq!(point, port.anchor);
                    } else {
                        assert!(
                            contains(placed.nodes[&id].bounds, point),
                            "edge {:?} does not touch node {id:?} at {point:?}",
                            edge.id
                        );
                    }
                }
                if prepared.engine == engine {
                    let paths = &placed.edge_curves[&edge.id];
                    assert_eq!(paths[0].start, route[0]);
                    assert_eq!(paths.last().unwrap().end(), *route.last().unwrap());
                }
            }
            if input == CHECKOUT {
                let node = |label| {
                    graph
                        .nodes
                        .iter()
                        .find(|node| name(&graph, node.id) == label)
                        .unwrap()
                };
                let system = node("Checkout system");
                let system_bounds = placed.nodes[&system.id].bounds;
                let actor = placed.nodes[&node("Customer").id].bounds;
                let pay = placed.nodes[&node("Pay").id].bounds;
                assert!(actor.origin.y + actor.size.height < system_bounds.origin.y);
                let heading_bottom =
                    placed.nodes[&system.id].labels[0].y + system.labels[0].size.height;
                assert!(pay.origin.y > heading_bottom);
                for label in ["Verify card", "Send receipt"] {
                    assert!(placed.nodes[&node(label).id].bounds.origin.y > pay.origin.y);
                }
            }
            let options = ExportOptions::default();
            assert!(!Svg
                .export(&prepared.scene, &options)
                .unwrap()
                .bytes
                .is_empty());
            assert!(Png::default()
                .export(&prepared.scene, &options)
                .unwrap()
                .bytes
                .starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }

    // The return leg is curved around both nested Class packages and ends
    // in an open arrow at Request. Test the scene shaft and actual raster ink.
    let dot = prepare(&app, CLASSES, Some(engine));
    let graph = compound::<Class>(&dot);
    let edge = graph
        .edges
        .iter()
        .find(|edge| name(&graph, edge.from) == "Carrier" && name(&graph, edge.to) == "Request")
        .unwrap();
    let paths = &placement(&dot).edge_curves[&edge.id];
    let path = paths.last().unwrap();
    let segment = path.segments.last().unwrap();
    let items: Vec<_> = dot
        .scene
        .items
        .iter()
        .filter(|item| item.occurrence == Some(edge.id))
        .filter(|item| matches!(item.paint, Paint::Path { .. } | Paint::StyledPath { .. }))
        .cloned()
        .collect();
    let commands: Vec<_> = items
        .iter()
        .flat_map(|item| match &item.paint {
            Paint::Path { commands, .. } | Paint::StyledPath { commands, .. } => {
                commands.as_slice()
            }
            _ => unreachable!(),
        })
        .copied()
        .collect();
    assert!(commands.contains(&PathCommand::Cubic(
        segment.control1,
        segment.control2,
        segment.end
    )));
    let wing = commands
        .windows(3)
        .find_map(|points| match points {
            [PathCommand::Move(left), PathCommand::Line(tip), PathCommand::Line(right)]
                if *tip == segment.end =>
            {
                Some(Point {
                    x: f64::midpoint(left.x, right.x),
                    y: f64::midpoint(left.y, right.y),
                })
            }
            _ => None,
        })
        .expect("open arrow at the semantic target");
    let dx = segment.control2.x - segment.end.x;
    let dy = segment.control2.y - segment.end.y;
    let cross = |point: Point| dx * (point.y - segment.end.y) - dy * (point.x - segment.end.x);
    assert!(
        cross(wing).abs() < 1e-6,
        "arrowhead is angled away from the endpoint tangent"
    );
    assert!(dx * (wing.x - segment.end.x) + dy * (wing.y - segment.end.y) > 0.0);
    let options = ExportOptions {
        scale: 2.0,
        ..ExportOptions::default()
    };
    let isolated = Scene {
        size: dot.scene.size,
        items,
        lines: Vec::new(),
    };
    let svg = Svg.export(&isolated, &options).unwrap();
    let svg = std::str::from_utf8(&svg.bytes).unwrap();
    assert!(roxmltree::Document::parse(svg)
        .unwrap()
        .descendants()
        .any(|n| n.attribute("d").is_some_and(|d| d.contains('C'))));

    let mut start = path.start;
    for curve in &path.segments {
        let at_mid = |a, b, c, d| (a + 3.0 * b + 3.0 * c + d) / 8.0;
        let midpoint = Point {
            x: at_mid(start.x, curve.control1.x, curve.control2.x, curve.end.x),
            y: at_mid(start.y, curve.control1.y, curve.control2.y, curve.end.y),
        };
        let chord = Point {
            x: f64::midpoint(start.x, curve.end.x),
            y: f64::midpoint(start.y, curve.end.y),
        };
        if (midpoint.x - chord.x).hypot(midpoint.y - chord.y) > 6.0 {
            let png = Png::default().export(&isolated, &options).unwrap();
            let mut reader = png::Decoder::new(std::io::Cursor::new(png.bytes))
                .read_info()
                .unwrap();
            let mut data = vec![0; reader.output_buffer_size().unwrap()];
            let info = reader.next_frame(&mut data).unwrap();
            let ink = |point: Point| {
                let x = (point.x * options.scale) as usize;
                let y = (point.y * options.scale) as usize;
                (y - 1..=y + 1).any(|row| {
                    (x - 1..=x + 1).any(|column| data[row * info.line_size + column * 4 + 3] > 80)
                })
            };
            assert!(ink(midpoint), "PNG missed the curve midpoint {midpoint:?}");
            assert!(
                !ink(chord),
                "PNG ink at the straight chord midpoint {chord:?}"
            );
            return;
        }
        start = curve.end;
    }
    panic!("fixture did not exercise a visibly curved segment");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
#[ignore = "requires a host Graphviz 13+ installation and plugins"]
fn native_graphviz_self_relation_loops_outside_a_compound() {
    graphviz_self_relation_loops_outside_a_compound("graphviz");
}

#[test]
fn rust_graphviz_self_relation_loops_outside_a_compound() {
    graphviz_self_relation_loops_outside_a_compound("graphviz-rust");
}

fn graphviz_self_relation_loops_outside_a_compound(engine: &str) {
    let app = app();
    let dot = prepare(
        &app,
        "@startuml\ncomponent X {\ncomponent Y\n}\nX --> X : retry\n@enduml\n",
        Some(engine),
    );
    let graph = structural(&dot);
    let edge = &graph.edges[0];
    assert_eq!(edge.from, edge.to);
    let placed = placement(&dot);
    let bounds = placed.nodes[&edge.from].bounds;
    let right = bounds.origin.x + bounds.size.width;
    let path = &placed.edge_curves[&edge.id][0];
    for tip in [path.start, path.end()] {
        assert!((tip.x - right).abs() < 0.8);
        assert!(contains(bounds, tip));
    }
    assert!((path.start.y - path.end().y).abs() > 5.0);
    let shaft = &placed.edges[&edge.id];
    assert!(shaft.route.iter().any(|point| point.x > right + 12.0));
    let label = shaft.label.unwrap();
    assert!(label.x > right);
    assert!(label.x + edge.label.as_ref().unwrap().size.width < placed.size.width);
}

fn contains(bounds: Rect, point: Point) -> bool {
    let epsilon = 0.8;
    point.x >= bounds.origin.x - epsilon
        && point.y >= bounds.origin.y - epsilon
        && point.x <= bounds.origin.x + bounds.size.width + epsilon
        && point.y <= bounds.origin.y + bounds.size.height + epsilon
}

#[test]
fn application_default_is_below_the_authored_request() {
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    let mut pipeline = compound_uml_pipeline::<Class>(font());
    pipeline.register_engine("local-default", diagrs::elk::Elk::default());
    pipeline.set_default_engine("local-default");
    app.register_pipeline(pipeline).unwrap();

    let authored = FLAT_CLASS.replacen("@startuml\n", "@startuml\n!pragma layout elk\n", 1);
    assert_eq!(prepare(&app, FLAT_CLASS, None).engine, "local-default");
    assert_eq!(prepare(&app, &authored, None).engine, "elk");
    assert_eq!(
        prepare(&app, &authored, Some("local-default")).engine,
        "local-default"
    );
}
