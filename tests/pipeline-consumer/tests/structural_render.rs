#![cfg(feature = "render")]

use std::io::Cursor;

use diagrs::{
    elk::Elk,
    graphics::{
        Alpha, Artifact, Color, ExportError, ExportOptions, Exporter, Font, LayoutCapabilities,
        LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, OccurrenceId, Paint, PathCommand,
        PixelFormat, Pixels, Point, Presenter, Rasterizer, Rect, Scene, Size, Strength,
    },
    png::Png,
    structural::{
        presentation::{
            LabelContent, MeasuredGraph, ModelObject, PlacedEdge, PlacedGraph, PlacedNode,
            PlacedPort, Side, StructuralPresenter, View, LABEL_INSET,
        },
        Model, Presentation, Structural,
    },
    structural_pipeline,
    svg::Svg,
    Application, Block, Family, Prepared, RenderErrorKind, RenderOptions, RenderPipeline,
    SourceFile,
};

const COMPOUND: &str = include_str!("../fixtures/m3/compound.puml");
const HIDDEN: &str = include_str!("../../plantuml-baseline/cases/hidden-edge/input.puml");

fn font() -> Font {
    Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap()
}

fn elk_app(font: Font) -> Application {
    let mut app = Application::new();
    let mut pipeline = structural_pipeline(font);
    pipeline.set_default_engine("elk");
    app.register_pipeline(pipeline).unwrap();
    app
}

fn analyze(text: &str) -> (SourceFile, Block) {
    let source = SourceFile::new("diagram.puml", text);
    let block = diagrs::plantuml::Document::scan(&source)
        .expand(0, &|_: &std::path::Path, _: &std::path::Path| None)
        .unwrap()
        .analyze();
    assert!(block.validate_strict().is_ok(), "{:?}", block.diagnostics());
    (source, block)
}

fn export(scene: &Scene, adapter: &impl Exporter) -> Artifact {
    adapter.export(scene, &ExportOptions::default()).unwrap()
}

fn placement(prepared: &Prepared) -> &PlacedGraph {
    prepared.placement().unwrap()
}

fn view(prepared: &Prepared) -> &View {
    prepared.view().unwrap()
}

fn assert_source(prepared: &Prepared, source: &SourceFile, block: &Block) {
    let model = block.model::<Structural>().unwrap();
    let view = view(prepared);
    let (component_id, association) = view
        .occurrences()
        .find(|(_, association)| {
            matches!(association.model, ModelObject::Element(id)
            if model.element(id).unwrap().alias.as_deref() == Some("A"))
        })
        .unwrap();
    let ModelObject::Element(component) = association.model else {
        unreachable!()
    };
    assert_eq!(model.ancestors(component).count(), 2);
    assert!(source
        .slice(association.origin.location())
        .unwrap()
        .starts_with("component \"Обработка"));
    assert!(prepared
        .scene
        .items
        .iter()
        .any(|item| item.occurrence == Some(component_id)));
    let item = prepared
        .scene
        .items
        .iter()
        .find(|item| {
            matches!(item.paint, Paint::Path { .. })
                && item.occurrence.is_some_and(|id| {
                    view.association(id).is_some_and(|association| {
                        matches!(association.model, ModelObject::Relation(_))
                    })
                })
        })
        .unwrap();
    let relation = view.association(item.occurrence.unwrap()).unwrap();
    let ModelObject::Relation(id) = relation.model else {
        panic!("expected model relation")
    };
    assert_eq!(&model.relation(id).unwrap().origin, &relation.origin);
    assert_eq!(
        source.slice(relation.origin.location()),
        Some("send --> receive : отправка")
    );
}

fn decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(
        (info.color_type, info.bit_depth),
        (png::ColorType::Rgba, png::BitDepth::Eight)
    );
    (info.width, info.height, pixels)
}

#[test]
fn inline_sprite_reserves_width_and_shares_the_text_baseline() {
    let source = |name| {
        format!(
            r#"@startuml
sprite ${name} {{
F0F
0F0
F0F
}}
component "Pay <${name}> here" as API
@enduml"#
        )
    };
    let (authored, block) = analyze(&source("mark"));
    let (_, renamed) = analyze(&source("another_icon"));
    let element = &block.model::<Structural>().unwrap().elements()[0];
    assert_eq!(element.alias.as_deref(), Some("API"));
    assert_eq!(element.name, "Pay <$mark> here");
    assert_eq!(
        authored.slice(element.origin.location()),
        Some(r#"component "Pay <$mark> here" as API"#)
    );

    let app = elk_app(font());
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let renamed = app.prepare(&renamed, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let node = &view.nodes[0];
    let geometry = &placement(&prepared).nodes[&node.id];
    let presenter = StructuralPresenter::new(font());
    let measured = presenter.measure(view);
    let label = &measured.nodes[0].labels[0];
    let LabelContent::Inline(runs) = &label.content else {
        panic!("expected inline runs")
    };
    let [before, sprite, after] = runs.as_slice() else {
        panic!("expected text, sprite, text")
    };
    let (
        LabelContent::Text(before_text, _),
        LabelContent::Sprite(pixels),
        LabelContent::Text(after_text, _),
    ) = (&before.content, &sprite.content, &after.content)
    else {
        panic!("missing sprite or adjacent text")
    };
    assert_eq!(pixels.dimensions(), (3, 3));
    assert_eq!(before_text.lines[0].text, "Pay ");
    assert_eq!(after_text.lines[0].text, " here");
    assert_eq!(sprite.offset.x, before_text.size.width);
    assert_eq!(after.offset.x, sprite.offset.x + 3.0);
    let baseline = before.offset.y + before_text.lines[0].baseline;
    assert_eq!(baseline, after.offset.y + after_text.lines[0].baseline);
    assert!((sprite.offset.y + 3.0 - baseline).abs() < 1e-9);
    assert_eq!(
        geometry.bounds.size.width,
        label.size.width + LABEL_INSET + measured.nodes[0].label_right_inset()
    );

    let svg = export(&prepared.scene, &Svg);
    assert_eq!(svg.bytes, export(&renamed.scene, &Svg).bytes);
    let svg = std::str::from_utf8(&svg.bytes).unwrap();
    let xml = roxmltree::Document::parse(svg).unwrap();
    let titles: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("title"))
        .filter_map(|n| n.text())
        .collect();
    assert_eq!(titles, ["Pay ", " here"]);
    let origin = geometry.labels[0].offset(sprite.offset);
    let transform = format!("translate({} {})", origin.x, origin.y);
    assert!(xml
        .descendants()
        .any(|n| n.attribute("transform") == Some(&transform)
            && n.children()
                .any(|p| p.has_tag_name("path") && p.attribute("fill") == Some("#1e2a39"))));

    let png = export(&prepared.scene, &Png::default());
    assert_eq!(png.bytes, export(&renamed.scene, &Png::default()).bytes);
    let (width, _, pixels) = decode(&png.bytes);
    let center =
        ((origin.y + 1.5).floor() as u32 * width + (origin.x + 1.5).floor() as u32) as usize * 4;
    assert!(pixels[center] < 180, "the middle sprite pixel is visible");

    let mut narrow = view.clone();
    narrow.nodes[0].style.wrap_width = before_text.size.width + 3.0 + 1.0;
    let narrow = presenter.measure(&narrow);
    let new_label = &narrow.nodes[0].labels[0];
    let LabelContent::Inline(runs) = &new_label.content else {
        panic!("expected wrapped inline runs")
    };
    assert!(new_label.size.height > label.size.height);
    let LabelContent::Text(last_line, _) = &runs[2].content else {
        panic!("expected text on the second line");
    };
    assert!((runs[2].offset.x - (new_label.size.width - last_line.size.width) / 2.0).abs() < 1e-9);
    assert!(runs[2].offset.y > runs[0].offset.y);
}

#[test]
fn elk_places_nested_ports_and_shared_text_exports() {
    let (source, block) = analyze(COMPOUND);
    let font = font();
    let app = elk_app(font.clone());
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let placed = placement(&prepared);
    assert_eq!(prepared.engine, "elk");
    assert!(prepared.warnings.is_empty(), "{:?}", prepared.warnings);
    assert_eq!(placed.nodes.len(), 6);
    let [edge] = view.edges.as_slice() else {
        panic!("expected one edge")
    };
    let route = &placed.edges[&edge.id];
    assert_eq!(
        route.route.len(),
        4,
        "the fixed-side ports use one clear cross-container channel"
    );
    let mut endpoint_bounds = Vec::new();
    for (id, x_side, point) in [
        (edge.from, Side::East, route.route.first()),
        (edge.to, Side::West, route.route.last()),
    ] {
        let port = view.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(port.side.as_ref().unwrap().value, x_side);
        let owner = placed.nodes[&port.parent.unwrap()].bounds;
        let anchor = placed.ports[&id].anchor;
        let expected_x = owner.origin.x
            + if x_side == Side::East {
                owner.size.width
            } else {
                0.0
            };
        assert!((anchor.x - expected_x).abs() < 0.00001);
        assert!((owner.origin.y..=owner.origin.y + owner.size.height).contains(&anchor.y));
        assert_eq!(point, Some(&anchor));
        endpoint_bounds.push(owner);
    }
    let presenter = StructuralPresenter::new(font.clone());
    let measured = presenter.measure(view);
    let label = Rect {
        origin: route.label.unwrap(),
        size: measured.edges[0].label.as_ref().unwrap().size,
    };
    assert!(route.route.windows(2).all(|pair| {
        let [a, b] = [pair[0], pair[1]];
        a.x.max(b.x) + 0.5 <= label.origin.x
            || a.x.min(b.x) - 0.5 >= label.origin.x + label.size.width
            || a.y.max(b.y) + 0.5 <= label.origin.y
            || a.y.min(b.y) - 0.5 >= label.origin.y + label.size.height
    }));
    for bounds in endpoint_bounds {
        assert!(
            label.origin.x >= bounds.origin.x + bounds.size.width
                || label.origin.x + label.size.width <= bounds.origin.x
                || label.origin.y >= bounds.origin.y + bounds.size.height
                || label.origin.y + label.size.height <= bounds.origin.y
        );
    }
    assert_source(&prepared, &source, &block);

    let component = view
        .nodes
        .iter()
        .find(|node| node.labels[0].starts_with("Обработка"))
        .unwrap();
    let ModelObject::Element(id) = view.association(component.id).unwrap().model else {
        unreachable!()
    };
    let computed = &block.presentation::<Presentation>().unwrap().elements[&id];
    assert_eq!(
        source.slice(computed.fill.as_ref().unwrap().origin.location()),
        Some("BackgroundColor #ddffdd")
    );
    assert_eq!(
        source.slice(computed.font_size.as_ref().unwrap().origin.location()),
        Some("FontSize 19")
    );
    assert_eq!(
        (component.style.fill, component.style.font_size),
        (Color(221, 255, 221), 19.0)
    );

    let node = &placed.nodes[&component.id];
    let label = &measured
        .nodes
        .iter()
        .find(|node| node.id == component.id)
        .unwrap()
        .labels[0];
    let LabelContent::Text(text, _) = &label.content else {
        panic!("expected a measured text label");
    };
    assert_eq!(
        text.lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>(),
        ["Обработка платёжных", "поручений"]
    );
    let mut recolored = view.clone();
    recolored
        .nodes
        .iter_mut()
        .find(|node| node.id == component.id)
        .unwrap()
        .style
        .fill = Color(80, 90, 100);
    let repainted = presenter.paint_measured(&recolored, &measured, placed);
    assert!(repainted.items.iter().any(|item| matches!(item.paint,
        Paint::Box { bounds, fill: Color(80, 90, 100), .. } if bounds == node.bounds)));

    let svg = export(&prepared.scene, &Svg);
    assert_eq!(svg.media_type, "image/svg+xml");
    let xml = roxmltree::Document::parse(std::str::from_utf8(&svg.bytes).unwrap()).unwrap();
    assert!(xml
        .descendants()
        .any(|item| item.has_tag_name("rect") && item.attribute("fill") == Some("#ddffdd")));
    let origin = node.labels[0];
    let transform = format!("translate({} {})", origin.x, origin.y);
    let svg_text = xml
        .descendants()
        .find(|item| item.attribute("transform") == Some(transform.as_str()))
        .unwrap();
    let lines: Vec<_> = svg_text
        .descendants()
        .filter(|item| item.has_tag_name("title"))
        .map(|item| item.text().unwrap())
        .collect();
    assert_eq!(lines, ["Обработка платёжных", "поручений"]);

    let fonts = [font];
    let png = Png::default()
        .export(
            &prepared.scene,
            &ExportOptions {
                scale: 1.0,
                fonts: &fonts,
            },
        )
        .unwrap();
    assert_eq!(png.media_type, "image/png");
    let (width, height, pixels) = decode(&png.bytes);
    assert_eq!(
        (f64::from(width), f64::from(height)),
        (placed.size.width.ceil(), placed.size.height.ceil())
    );
    let left = origin.x.floor() as u32;
    let right = (origin.x + text.size.width).ceil() as u32;
    let line_height = text.size.height / text.lines.len() as f64;
    let ink_columns: Vec<_> = (0..text.lines.len())
        .map(|i| {
            let first = (origin.y + line_height * i as f64).ceil() as u32;
            let last = (origin.y + line_height * (i + 1) as f64).floor() as u32;
            (left..right)
                .filter(|&x| {
                    (first..last).any(|y| {
                        let at = ((y * width + x) * 4) as usize;
                        pixels[at..at + 4] == [30, 42, 57, 255]
                    })
                })
                .count()
        })
        .collect();
    assert!(
        ink_columns[0] > ink_columns[1] && ink_columns[1] > 30,
        "{ink_columns:?}"
    );

    let mut enlarged = view.clone();
    enlarged
        .nodes
        .iter_mut()
        .find(|node| node.id == component.id)
        .unwrap()
        .style
        .font_size = 27.0;
    let new_measurement = presenter.measure(&enlarged);
    assert!(
        new_measurement
            .nodes
            .iter()
            .find(|node| node.id == component.id)
            .unwrap()
            .size
            .height
            > measured
                .nodes
                .iter()
                .find(|node| node.id == component.id)
                .unwrap()
                .size
                .height
    );
}

#[test]
fn hidden_order_and_constraint_diagnostics() {
    let (source, block) = analyze(HIDDEN);
    let presenter = StructuralPresenter::new(font());
    let view = presenter.view_with_source(block.model::<Structural>().unwrap(), &block);
    let mut measured = presenter.measure(&view);
    let edge = &measured.edges[0];
    let hint = edge.direction.as_ref().unwrap();
    assert_eq!(hint.strength, Strength::Preference);
    assert_eq!(
        source.slice(hint.origin.location()),
        Some("A -[hidden]right-> B")
    );
    let origin = hint.origin.clone();
    let placed = Elk::default()
        .place(&measured, LayoutOptions::default())
        .unwrap();
    assert!(placed.warnings.is_empty());
    assert!(
        placed.placement.nodes[&edge.from].bounds.origin.x
            < placed.placement.nodes[&edge.to].bounds.origin.x
    );
    let scene = presenter.paint_measured(&view, &measured, &placed.placement);
    assert!(scene
        .items
        .iter()
        .all(|item| item.occurrence != Some(edge.id)));
    assert!(scene.lines.is_empty());

    // A strict self-order is unsatisfiable, regardless of other placement choices.
    measured.edges[0].to = measured.edges[0].from;
    let output = Elk::default()
        .place(&measured, LayoutOptions::default())
        .unwrap();
    assert_eq!(output.warnings[0].origin.as_deref(), Some(&origin));
    measured.edges[0].direction.as_mut().unwrap().strength = Strength::Required;
    let Err(error) = Elk::default().place(&measured, LayoutOptions::default()) else {
        panic!("expected constraint diagnostic")
    };
    assert_eq!(error.origin.as_deref(), Some(&origin));
}

#[test]
fn concurrent_calls_leave_the_application_default_intact() {
    let (_, block) = analyze(" @startuml\ncomponent A\ncomponent B\nA -right-> B\n@enduml\n");
    let app = elk_app(font());
    let distance = |spacing| {
        let options = RenderOptions {
            engine: None,
            layout: LayoutOptions {
                rank_spacing: spacing,
                node_spacing: None,
            },
        };
        let prepared = app.prepare(&block, options).unwrap();
        let edge = &view(&prepared).edges[0];
        let nodes = &placement(&prepared).nodes;
        (
            nodes[&edge.to].bounds.origin.x
                - nodes[&edge.from].bounds.origin.x
                - nodes[&edge.from].bounds.size.width,
            edge.id,
        )
    };
    std::thread::scope(|scope| {
        let short = scope.spawn(|| distance(Some(30.0)));
        let long = scope.spawn(|| distance(Some(130.0)));
        let baseline = distance(None);
        for ((gap, occurrence), expected) in [
            (short.join().unwrap(), 30.0),
            (long.join().unwrap(), 130.0),
            (baseline, 22.0),
        ] {
            assert_eq!(occurrence, baseline.1);
            assert!(
                (gap - expected).abs() < 0.0001,
                "{gap} differs from {expected}"
            );
        }
    });
    assert!((distance(None).0 - 22.0).abs() < 0.0001);
}

const EXTENSION: &str = include_str!("../fixtures/m3/extension.puml");

struct ExtraBand {
    inner: StructuralPresenter,
}

impl ExtraBand {
    fn extend(&self, mut view: View, model: &Model) -> View {
        view.retain(|id| model.element(id).unwrap().name != "Unused");
        view.nodes
            .iter_mut()
            .find(|node| node.labels == ["A"])
            .unwrap()
            .labels
            .push("ID".into());
        view
    }
}

impl Presenter for ExtraBand {
    type Family = Structural;
    type View = View;
    type Measured = MeasuredGraph;
    type Placement = PlacedGraph;

    fn view(&self, model: &Model) -> View {
        self.extend(self.inner.view(model), model)
    }

    fn view_with_source(&self, model: &Model, block: &Block) -> View {
        self.extend(self.inner.view_with_source(model, block), model)
    }

    fn measure(&self, view: &View) -> MeasuredGraph {
        self.inner.measure(view)
    }

    fn paint(&self, view: &View, placement: &PlacedGraph) -> Scene {
        self.inner.paint(view, placement)
    }

    fn paint_with_measurements(
        &self,
        view: &View,
        measured: &MeasuredGraph,
        placement: &PlacedGraph,
    ) -> Scene {
        self.inner.paint_measured(view, measured, placement)
    }
}

#[test]
fn external_presenter_can_edit_formatted_rectangle_labels() {
    let (_, block) = analyze("@startuml\nrectangle \"== A\" as A\n@enduml");
    let presenter = ExtraBand {
        inner: StructuralPresenter::new(font()),
    };
    let mut view = presenter.view_with_source(block.model::<Structural>().unwrap(), &block);
    let measured_labels = |view: &View| {
        presenter.measure(view).nodes[0]
            .labels
            .iter()
            .map(|label| match &label.content {
                LabelContent::Text(text, _) => text.lines[0].text.clone(),
                _ => panic!("expected a measured text label"),
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(measured_labels(&view), ["A", "ID"]);
    view.nodes[0].labels[0] = "Renamed".to_owned();
    assert_eq!(measured_labels(&view), ["Renamed", "ID"]);
}

/// A fixture engine with predetermined origins in root space.
struct FixtureEngine {
    observed_height: std::sync::Arc<std::sync::Mutex<Vec<f64>>>,
}

impl LayoutEngine<MeasuredGraph, PlacedGraph> for FixtureEngine {
    fn capabilities(&self) -> LayoutCapabilities {
        LayoutCapabilities {
            rank_spacing: true,
            node_spacing: false,
        }
    }

    fn place(
        &self,
        measured: &MeasuredGraph,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
        options.validate(self.capabilities())?;
        let spacing = options.rank_spacing.unwrap_or(95.0);
        let edge = &measured.edges[0];
        let left_port = measured
            .ports
            .iter()
            .find(|port| port.id == edge.from)
            .unwrap();
        let right_port = measured
            .ports
            .iter()
            .find(|port| port.id == edge.to)
            .unwrap();
        assert_eq!(
            (left_port.side.value, right_port.side.value),
            (Side::East, Side::West)
        );
        let owners = [left_port.owner, right_port.owner];
        let mut placed = PlacedGraph {
            size: Size {
                width: 440.0 + spacing,
                height: 190.0,
            },
            ..PlacedGraph::default()
        };
        for node in &measured.nodes {
            let origins = [
                Point { x: 65.0, y: 20.0 },
                Point { x: 100.0, y: 50.0 },
                Point {
                    x: 140.0 - node.size.width,
                    y: 72.0,
                },
                Point {
                    x: 160.0 + spacing,
                    y: 20.0,
                },
                Point {
                    x: 170.0 + spacing,
                    y: 50.0,
                },
                Point {
                    x: 180.0 + spacing,
                    y: 72.0,
                },
            ];
            let index = measured
                .nodes
                .iter()
                .position(|candidate| candidate.id == node.id)
                .unwrap();
            let origin = origins[index];
            let size = if owners.contains(&node.id) {
                node.size
            } else {
                Size {
                    width: 120.0,
                    height: 125.0 - origin.y / 2.0,
                }
            };
            let mut cursor = origin.offset(Point {
                x: LABEL_INSET,
                y: LABEL_INSET,
            });
            let labels = node
                .labels
                .iter()
                .map(|label| {
                    let origin = cursor;
                    cursor.y += label.size.height;
                    origin
                })
                .collect();
            placed.nodes.insert(
                node.id,
                PlacedNode {
                    bounds: Rect { origin, size },
                    labels,
                },
            );
        }
        self.observed_height
            .lock()
            .unwrap()
            .push(placed.nodes[&left_port.owner].bounds.size.height);
        let start = Point { x: 140.0, y: 80.0 };
        let end = Point {
            x: 180.0 + spacing,
            y: 80.0,
        };
        for (port, anchor) in [(left_port, start), (right_port, end)] {
            let half = Point {
                x: -port.size.width / 2.0,
                y: -port.size.height / 2.0,
            };
            placed.ports.insert(
                port.id,
                PlacedPort {
                    bounds: Rect {
                        origin: anchor.offset(half),
                        size: port.size,
                    },
                    anchor,
                    label: anchor.offset(Point { x: 8.0, y: -22.0 }),
                },
            );
        }
        placed.edges.insert(
            edge.id,
            PlacedEdge {
                route: vec![start, end],
                label: Some(start.offset(Point { x: 6.0, y: 4.0 })),
            },
        );
        Ok(LayoutOutput {
            placement: placed,
            warnings: Vec::new(),
        })
    }
}

/// A separate adapter consuming the same ordered items and measured text.
struct TextBands;

impl Exporter for TextBands {
    fn export(&self, scene: &Scene, _: &ExportOptions) -> Result<Artifact, ExportError> {
        let bands: Vec<_> = scene
            .items
            .iter()
            .filter_map(|item| match &item.paint {
                Paint::Text { text, .. } => Some(
                    text.lines
                        .iter()
                        .map(|line| line.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\n"),
                ),
                _ => None,
            })
            .collect();
        Ok(Artifact {
            media_type: "text/plain".into(),
            bytes: bands.join("\n").into_bytes(),
        })
    }
}

#[test]
fn external_engine_and_presenter_share_the_production_exporters() {
    let (source, block) = analyze(EXTENSION);
    let mut app = Application::new();
    let height = std::sync::Arc::<std::sync::Mutex<Vec<f64>>>::default();
    let presenter = ExtraBand {
        inner: StructuralPresenter::new(font()),
    };
    let before = presenter
        .inner
        .measure(&presenter.inner.view(block.model::<Structural>().unwrap()));
    let mut pipeline = RenderPipeline::new(presenter);
    pipeline.register_engine(
        "fixture",
        FixtureEngine {
            observed_height: height.clone(),
        },
    );
    pipeline.register_engine("elk", Elk::default());
    pipeline.register_engine("Alternate", Elk::default());
    pipeline.set_library_engine("elk");
    pipeline.set_default_engine("fixture");
    app.register_pipeline(pipeline).unwrap();
    app.register_exporter("svg", Svg);
    app.register_exporter("bands", TextBands);

    let one_call = RenderOptions {
        engine: Some("FIXTURE"),
        layout: LayoutOptions {
            rank_spacing: Some(140.0),
            ..LayoutOptions::default()
        },
    };
    let custom = app.prepare(&block, one_call).unwrap();
    let normal = app.prepare(&block, RenderOptions::default()).unwrap();
    let edge = &view(&custom).edges[0];
    let route = &placement(&custom).edges[&edge.id];
    assert_eq!(
        route.route,
        [Point { x: 140.0, y: 80.0 }, Point { x: 320.0, y: 80.0 }]
    );
    assert_eq!(placement(&normal).edges[&edge.id].route[1].x, 275.0);
    let placed_a = &placement(&custom).nodes[&view(&custom).nodes[2].id];
    assert_eq!(placed_a.labels.len(), 2);
    assert!(height.lock().unwrap()[0] > before.nodes[2].size.height);

    let svg = app
        .export(&custom.scene, "svg", &ExportOptions::default())
        .unwrap();
    assert_eq!(svg.media_type, "image/svg+xml");
    let xml = roxmltree::Document::parse(std::str::from_utf8(&svg.bytes).unwrap()).unwrap();
    assert!(xml.descendants().any(|item| {
        item.attribute("d")
            .is_some_and(|path| path.starts_with("M140 80 L320 80 "))
    }));
    let extra_band = xml
        .descendants()
        .find(|item| item.has_tag_name("title") && item.text() == Some("ID"))
        .unwrap();
    let origin = placed_a.labels[1];
    let transform = format!("translate({} {})", origin.x, origin.y);
    assert_eq!(
        extra_band
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .attribute("transform"),
        Some(transform.as_str())
    );
    let text = app
        .export(&custom.scene, "bands", &ExportOptions::default())
        .unwrap();
    assert_eq!(text.media_type, "text/plain");
    assert!(std::str::from_utf8(&text.bytes)
        .unwrap()
        .contains("\nA\nID\n"));

    let Err(error) = app.export(&custom.scene, "missing", &ExportOptions::default()) else {
        panic!("expected missing output adapter diagnostic");
    };
    assert!(error.0.contains("missing"));

    let elk = app
        .prepare(
            &block,
            RenderOptions {
                engine: Some("elk"),
                ..RenderOptions::default()
            },
        )
        .unwrap();
    let model = block.model::<Structural>().unwrap();
    for prepared in [&custom, &elk] {
        let view = view(prepared);
        assert_eq!(view.occurrences().count(), 9);
        let a = view.association(view.nodes[2].id).unwrap();
        let ModelObject::Element(id) = a.model else {
            unreachable!()
        };
        assert_eq!(model.element(id).unwrap().name, "A");
        assert_eq!(source.slice(a.origin.location()), Some("component A {"));
        let stroke = prepared
            .scene
            .items
            .iter()
            .find(|item| {
                matches!(item.paint, Paint::Path { .. })
                    && item.occurrence.is_some_and(|id| {
                        view.association(id).is_some_and(|association| {
                            matches!(association.model, ModelObject::Relation(_))
                        })
                    })
            })
            .unwrap();
        let related = view.association(stroke.occurrence.unwrap()).unwrap();
        let ModelObject::Relation(id) = related.model else {
            unreachable!()
        };
        assert_eq!(model.relation(id).unwrap().origin, related.origin);
        assert_eq!(
            source.slice(related.origin.location()),
            Some("send --> receive : delivery")
        );
    }

    let authored = EXTENSION.replace("@startuml", "@startuml\n!pragma layout AlTeRnAtE");
    let (_, block) = analyze(&authored);
    assert_eq!(
        app.prepare(&block, RenderOptions::default())
            .unwrap()
            .engine,
        "alternate"
    );
    assert_eq!(app.prepare(&block, one_call).unwrap().engine, "fixture");
    let unsupported = RenderOptions {
        engine: Some("fixture"),
        layout: LayoutOptions {
            node_spacing: Some(25.0),
            ..LayoutOptions::default()
        },
    };
    let Err(error) = app.prepare(&block, unsupported) else {
        panic!("expected unsupported option diagnostic")
    };
    assert!(
        matches!(error.kind, RenderErrorKind::Layout { engine, message }
        if engine == "fixture" && message.contains("Unsupported setting: node spacing"))
    );

    let authored = EXTENSION.replace("@startuml", "@startuml\n!pragma layout smetana");
    let (source, block) = analyze(&authored);
    let Err(error) = app.prepare(&block, RenderOptions::default()) else {
        panic!("expected source-engine diagnostic")
    };
    assert_eq!(error.family, Some(Structural::KEY));
    assert_eq!(
        error.kind,
        RenderErrorKind::MissingEngine {
            requested: Some("smetana".into())
        }
    );
    assert_eq!(source.slice(&error.source), Some("!pragma layout smetana"));
    assert!(block.model::<Structural>().is_some());
}

struct PaddedRasterizer;

impl Rasterizer for PaddedRasterizer {
    fn rasterize(&self, scene: &Scene, options: &ExportOptions) -> Result<Pixels, ExportError> {
        assert_eq!(scene.size.width, 1.0);
        assert_eq!(options.scale, 2.0);
        assert_eq!(options.fonts.len(), 1);
        Ok(Pixels {
            width: 2,
            height: 2,
            stride: 12,
            format: PixelFormat::Bgra8,
            alpha: Alpha::Premultiplied,
            bytes: vec![
                0, 0, 128, 128, 0, 0, 0, 0, 49, 49, 49, 49, 255, 0, 0, 255, 0, 64, 0, 127,
            ],
        })
    }
}

#[test]
fn png_uses_the_supplied_rasterizer_stride_and_alpha() {
    let scene = Scene {
        size: Size {
            width: 1.0,
            height: 1.0,
        },
        ..Scene::default()
    };
    let artifact = Png::new(PaddedRasterizer)
        .export(
            &scene,
            &ExportOptions {
                scale: 2.0,
                fonts: &[font()],
            },
        )
        .unwrap();
    assert_eq!(artifact.media_type, "image/png");
    let (width, height, bytes) = decode(&artifact.bytes);
    assert_eq!((width, height), (2, 2));
    assert_eq!(
        bytes,
        [255, 0, 0, 128, 0, 0, 0, 0, 0, 0, 255, 255, 0, 129, 0, 127]
    );
}

#[test]
fn nested_routes_and_unconnected_ports_have_root_space_positions() {
    let (_, block) = analyze("@startuml\npackage Outer {\ncomponent A {\nportout send\nport spare\n}\ncomponent B {\nportin receive\n}\nsend --> receive : delivery\n}\n@enduml\n");
    let presenter = StructuralPresenter::new(font());
    let mut view = presenter.view(block.model::<Structural>().unwrap());
    // Exercise explicit sides supplied by a presenter independently of the notation.
    let edge = &view.edges[0];
    for (id, side) in [(edge.from, Side::South), (edge.to, Side::North)] {
        view.nodes
            .iter_mut()
            .find(|node| node.id == id)
            .unwrap()
            .side
            .as_mut()
            .unwrap()
            .value = side;
    }
    let measured = presenter.measure(&view);
    let placed = Elk::default()
        .place(&measured, LayoutOptions::default())
        .unwrap()
        .placement;
    assert_eq!(placed.ports.len(), 3);
    let route = &placed.edges[&edge.id];
    assert_eq!(route.route.first(), Some(&placed.ports[&edge.from].anchor));
    assert_eq!(route.route.last(), Some(&placed.ports[&edge.to].anchor));
    let container = placed.nodes[&view.nodes[0].id].bounds.origin;
    assert!(container.x > 0.0 && container.y > 0.0);
    let label = route.label.unwrap();
    assert!(label.x >= container.x && label.y >= container.y);
}

#[test]
fn grouped_scene_preserves_paint_order_and_clips_at_export_scale() {
    use diagrs::graphics::Item;

    let size = Size {
        width: 10.0,
        height: 10.0,
    };
    let rect = |fill| Item {
        occurrence: None,
        paint: Paint::Box {
            bounds: Rect {
                origin: Point::default(),
                size,
            },
            fill,
            stroke: fill,
        },
    };
    let scene = Scene {
        size,
        items: vec![
            rect(Color(255, 0, 0)),
            Item {
                occurrence: None,
                paint: Paint::Group {
                    offset: Point { x: 2.0, y: 1.0 },
                    clip: Some(Rect {
                        origin: Point::default(),
                        size: Size {
                            width: 4.0,
                            height: 5.0,
                        },
                    }),
                    items: vec![rect(Color(0, 0, 255))],
                },
            },
        ],
        ..Scene::default()
    };
    let options = ExportOptions {
        scale: 2.0,
        ..ExportOptions::default()
    };
    let svg = Svg.export(&scene, &options).unwrap();
    let svg_text = std::str::from_utf8(&svg.bytes).unwrap();
    assert!(svg_text.contains(r#"viewBox="0 0 10 10""#));
    assert!(svg_text.contains(r#"transform="translate(2 1)" clip-path="url(#clip0)""#));
    let png = Png::default().export(&scene, &options).unwrap();
    let (width, height, bytes) = decode(&png.bytes);
    assert_eq!((width, height), (20, 20));
    let pixel = |x, y| {
        let start = (y * width as usize + x) * 4;
        &bytes[start..start + 4]
    };
    assert_eq!(pixel(5, 5), [0, 0, 255, 255]);
    assert_eq!(pixel(2, 5), [255, 0, 0, 255]);
    assert_eq!(pixel(13, 5), [255, 0, 0, 255]);
}

#[test]
fn same_side_port_labels_fit_without_overlapping() {
    let (_, block) = analyze(
        "@startuml\ncomponent A {\nportin input\nportout output\nportout first\nportout second\n}\n@enduml\n",
    );
    let presenter = StructuralPresenter::new(font());
    let view = presenter.view(block.model::<Structural>().unwrap());
    let measured = presenter.measure(&view);
    let placed = Elk::default()
        .place(&measured, LayoutOptions::default())
        .unwrap()
        .placement;
    let mut previous_bottom = 0.0;
    for port in &measured.ports {
        let placed_port = &placed.ports[&port.id];
        let top = placed_port.label.y;
        let left = placed_port.label.x;
        let bottom = top + port.label.size.height;
        let right = left + port.label.size.width;
        assert!(
            left >= 0.0 && top >= 0.0 && right <= placed.size.width && bottom <= placed.size.height
        );
        let owner = placed.nodes[&port.owner].bounds;
        if port.side.value == Side::West {
            assert!(right <= placed_port.bounds.origin.x);
        } else {
            assert!(left >= owner.origin.x + owner.size.width);
            assert!(top >= previous_bottom);
            previous_bottom = bottom;
        }
    }
}

#[test]
fn self_loop_label_is_placed_beside_its_route() {
    let (_, block) = analyze("@startuml\ncomponent A\nA --> A : self\n@enduml\n");
    let presenter = StructuralPresenter::new(font());
    let view = presenter.view(block.model::<Structural>().unwrap());
    let measured = presenter.measure(&view);
    let output = Elk::default()
        .place(&measured, LayoutOptions::default())
        .unwrap();
    let placed = output.placement;
    let route = &placed.edges[&view.edges[0].id];
    let label = route.label.unwrap();
    let size = measured.edges[0].label.as_ref().unwrap().size;
    let owner = placed.nodes[&view.nodes[0].id].bounds;
    assert!(label.x >= 0.0 && label.x + size.width <= placed.size.width);
    assert!(label.y >= owner.origin.y + owner.size.height);
    assert!(label.y + size.height <= placed.size.height);
    assert!(route
        .route
        .iter()
        .any(|point| (label.y - point.y).abs() <= size.height));
}

#[test]
fn component_symbols_reserve_space_beside_visible_stereotypes() {
    use diagrs::structural::ElementKind;

    let source = r#"@startuml
skinparam defaultTextAlignment center
package Group {
    component "Service" as A <<catalog.service>>
    rectangle "Batch worker" as R <<service>>
    interface "Ingress" as I
}
A --> [Implicit service]
@enduml"#;
    let (_, block) = analyze(source);
    let mut app = Application::new();
    let presenter = StructuralPresenter::new(font());
    app.register_pipeline(structural_pipeline(font())).unwrap();
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let visible = view(&prepared);
    let placed = placement(&prepared);
    let measured = presenter.measure(visible);
    for node in &visible.nodes {
        let measurement = measured
            .nodes
            .iter()
            .find(|item| item.id == node.id)
            .unwrap();
        let geometry = &placed.nodes[&node.id];
        let boxes: Vec<_> = prepared
            .scene
            .items
            .iter()
            .filter_map(|item| match &item.paint {
                Paint::Box { bounds, .. } if item.occurrence == Some(node.id) => Some(*bounds),
                _ => None,
            })
            .collect();
        if matches!(node.kind, ElementKind::Interface | ElementKind::Package) {
            assert!(boxes.is_empty());
            assert!(measurement.component_symbol.is_none());
            continue;
        }
        assert_eq!(boxes[0], geometry.bounds);
        if node.kind == ElementKind::Component {
            assert_eq!(boxes.len(), 4);
            let symbol = measurement.component_symbol.unwrap();
            let symbol_left =
                geometry.bounds.origin.x + geometry.bounds.size.width - LABEL_INSET - symbol.width;
            for (origin, label) in geometry.labels.iter().zip(&measurement.labels) {
                assert!(origin.x + label.size.width < symbol_left);
            }
            assert!(boxes[1..]
                .iter()
                .all(|rect| rect.origin.x >= symbol_left - 0.0001));
        } else {
            assert_eq!(boxes.len(), 1);
            assert!(measurement.component_symbol.is_none());
        }
    }

    let labels = |block| {
        let rendered = app.render(block, None, &Svg).unwrap();
        let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
        let xml = roxmltree::Document::parse(svg).unwrap();
        xml.descendants()
            .filter(|item| item.has_tag_name("title"))
            .filter_map(|item| item.text().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    assert!(labels(&block)
        .windows(2)
        .any(|pair| pair == ["«catalog.service»", "Service"]));
    assert!(labels(&block)
        .windows(2)
        .any(|pair| pair == ["«service»", "Batch worker"]));
    let (_, hidden) = analyze(&source.replace("@enduml", "hide stereotype\n@enduml"));
    assert!(labels(&hidden).iter().all(|label| !label.starts_with('«')));
    assert_eq!(
        hidden
            .model::<Structural>()
            .unwrap()
            .elements()
            .iter()
            .map(|elt| &elt.roles)
            .collect::<Vec<_>>(),
        block
            .model::<Structural>()
            .unwrap()
            .elements()
            .iter()
            .map(|elt| &elt.roles)
            .collect::<Vec<_>>(),
    );
}

#[test]
fn gallery_port_labels_clear_routes_and_shared_stem_has_a_marker() {
    let (_, block) = analyze(include_str!("../fixtures/m2/ports.puml"));
    let presenter = StructuralPresenter::new(font());
    let structural = presenter.view_with_source(block.model::<Structural>().unwrap(), &block);
    let measured = presenter.measure(&structural);
    let placed = Elk::default()
        .place(&measured, LayoutOptions::default())
        .unwrap()
        .placement;
    let scene = presenter.paint_measured(&structural, &measured, &placed);
    let crosses = |rect: Rect, a: Point, b: Point| {
        let min = rect.origin.offset(Point { x: -0.5, y: -0.5 });
        let max = rect.origin.offset(Point {
            x: rect.size.width + 0.5,
            y: rect.size.height + 0.5,
        });
        a.x.min(b.x) <= max.x
            && a.x.max(b.x) >= min.x
            && a.y.min(b.y) <= max.y
            && a.y.max(b.y) >= min.y
    };
    let events = measured
        .ports
        .iter()
        .find(|port| port.label.lines[0].text == "Events")
        .unwrap();
    for port in &measured.ports {
        let geometry = &placed.ports[&port.id];
        let text = Rect {
            origin: geometry.label,
            size: port.label.size,
        };
        assert!(text.origin.x >= 0.0 && text.origin.y >= 0.0);
        assert!(text.origin.x + text.size.width <= placed.size.width);
        assert!(text.origin.y + text.size.height <= placed.size.height);
        for edge in &measured.edges {
            let route = &placed.edges[&edge.id].route;
            assert!(route
                .windows(2)
                .all(|pair| (pair[0].x - pair[1].x).abs() < 1e-5
                    || (pair[0].y - pair[1].y).abs() < 1e-5));
            if edge.from == port.id {
                assert_eq!(route.first(), Some(&geometry.anchor));
            }
            if edge.to == port.id {
                assert_eq!(route.last(), Some(&geometry.anchor));
            }
            assert!(
                route
                    .windows(2)
                    .all(|pair| !crosses(text, pair[0], pair[1])),
                "{:?} overlays a route",
                port.label.lines[0].text
            );
        }
    }
    let marker = scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Path {
                commands,
                fill: Some(_),
                stroke: None,
            } if item.occurrence == Some(events.id) => Some(commands),
            _ => None,
        })
        .expect("Events should mark the split in its two incident routes");
    let [_, _, _, PathCommand::Line(bottom), PathCommand::Close] = marker.as_slice() else {
        panic!("expected a junction marker");
    };
    let branch = Point {
        x: bottom.x,
        y: bottom.y - 3.0,
    };
    assert!(measured
        .edges
        .iter()
        .filter(|edge| edge.to == events.id)
        .all(
            |edge| placed.edges[&edge.id].route.windows(2).any(|pair| crosses(
                Rect {
                    origin: branch,
                    size: Size::default()
                },
                pair[0],
                pair[1]
            ))
        ));
}

#[test]
fn explicit_components_and_implicit_interfaces_keep_distinct_shapes() {
    use diagrs::structural::ElementKind;

    let fixture = include_str!("../fixtures/m3/interface-glyphs.puml");
    let (source, block) = analyze(fixture);
    let model = block.model::<Structural>().unwrap();
    let mut app = Application::new();
    let presenter = StructuralPresenter::new(font());
    app.register_pipeline(structural_pipeline(font())).unwrap();
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let placed = placement(&prepared);
    let measured = presenter.measure(view);

    for (name, kind, implicit) in [
        ("Explicit", ElementKind::Component, false),
        ("Declared", ElementKind::Interface, false),
        ("Implicit", ElementKind::Interface, true),
        ("Bracketed", ElementKind::Component, true),
    ] {
        let element = model
            .elements()
            .iter()
            .find(|element| element.name == name)
            .unwrap();
        assert_eq!((element.kind, element.implicit), (kind, implicit));
        let (id, association) = view
            .occurrences()
            .find(|(_, association)| association.model == ModelObject::Element(element.id))
            .unwrap();
        assert!(source
            .slice(association.origin.location())
            .unwrap()
            .contains(name));
        let placed_node = &placed.nodes[&id];
        let node = measured
            .nodes
            .iter()
            .find(|measured| measured.id == id)
            .unwrap();
        let items: Vec<_> = prepared
            .scene
            .items
            .iter()
            .filter(|item| item.occurrence == Some(id))
            .collect();
        let geom = placed_node.bounds;
        let label = items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. } if text.lines[0].text == name => {
                    Some((*origin, text.size))
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(placed_node.labels, [label.0]);
        if kind == ElementKind::Interface {
            let diameter = node.interface_diameter.unwrap();
            assert_eq!(
                geom.size,
                Size {
                    width: diameter,
                    height: diameter
                }
            );
            assert!(
                node.size.width >= label.1.width && node.size.height > diameter + label.1.height
            );
            assert!(label.0.y > geom.origin.y + diameter);
            assert!(
                (label.0.x + label.1.width / 2.0 - geom.origin.x - diameter / 2.0).abs() < 0.0001
            );
            assert!(items.iter().any(|item| matches!(&item.paint,
                Paint::Path { commands, fill: Some(_), stroke: Some(_) }
                    if commands.iter().filter(|command| matches!(command, PathCommand::Cubic(..))).count() == 4)));
            assert!(!items
                .iter()
                .any(|item| matches!(item.paint, Paint::Box { .. })));
            assert!(node.component_symbol.is_none());
            let edge = view.edges.iter().find(|edge| edge.to == id).unwrap();
            let endpoint = placed.edges[&edge.id].route.last().unwrap();
            assert!((endpoint.x - geom.origin.x - diameter / 2.0).abs() < 0.0001);
            assert!((endpoint.y - geom.origin.y).abs() < 0.0001);
        } else {
            assert_eq!(
                items
                    .iter()
                    .filter(|item| matches!(item.paint, Paint::Box { .. }))
                    .count(),
                4
            );
            assert!(node.component_symbol.is_some() && node.interface_diameter.is_none());
        }
    }
}

#[test]
fn interface_route_points_follow_the_circumference_on_both_ends() {
    let (_, block) = analyze("@startuml\nleft to right direction\ncomponent A\ncomponent B\ncomponent C\ninterface I\nA --> I\nB --> I\nI --> C\n@enduml\n");
    let app = elk_app(font());
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let placed = placement(&prepared);
    let interface = view
        .nodes
        .iter()
        .find(|node| node.labels == ["I"])
        .unwrap()
        .id;
    let bounds = placed.nodes[&interface].bounds;
    let radius = bounds.size.width / 2.0;
    let center = bounds.origin.offset(Point {
        x: radius,
        y: radius,
    });
    let mut attachment_y = Vec::new();
    for edge in &view.edges {
        let route = &placed.edges[&edge.id].route;
        let (end, adjacent) = if edge.from == interface {
            (route[0], route[1])
        } else {
            let count = route.len();
            (route[count - 1], route[count - 2])
        };
        let distance = (end.x - center.x).hypot(end.y - center.y);
        assert!((distance - radius).abs() < 0.0001);
        assert_eq!(end.y, adjacent.y, "terminal segment must stay horizontal");
        if edge.to == interface {
            attachment_y.push(end.y);
        }
    }
    assert_ne!(
        attachment_y[0], attachment_y[1],
        "the two routes must exercise off-center contacts"
    );
}

#[test]
fn plantuml_uses_vertical_layering_unless_the_source_supplies_direction() {
    let source = include_str!("../fixtures/compatibility/component-layout.puml")
        .replace("!pragma layout ELK\n", "");
    let (_, block) = analyze(&source);
    let mut app = Application::new();
    let presenter = StructuralPresenter::new(font());
    app.register_pipeline(structural_pipeline(font())).unwrap();
    let axis = |graph: &PlacedGraph, view: &View| {
        let edge = &view.edges[0];
        let from = graph.nodes[&edge.from].bounds;
        let to = graph.nodes[&edge.to].bounds;
        (
            to.origin.y > from.origin.y + from.size.height,
            to.origin.x > from.origin.x + from.size.width,
        )
    };
    let default = app.prepare(&block, RenderOptions::default()).unwrap();
    match app.prepare(
        &block,
        RenderOptions {
            engine: Some("graphviz-rust"),
            ..RenderOptions::default()
        },
    ) {
        Ok(explicit) => assert_eq!(default.engine, explicit.engine),
        Err(error) => {
            assert_eq!(
                error.kind,
                RenderErrorKind::MissingEngine {
                    requested: Some("graphviz-rust".into())
                }
            );
            assert_eq!(default.engine, "elk");
        }
    }
    assert_eq!(axis(placement(&default), view(&default)), (true, false));

    let model = block.model::<Structural>().unwrap();
    let plain = presenter.view(model);
    let unconfigured = Elk::default()
        .place(&presenter.measure(&plain), LayoutOptions::default())
        .unwrap();
    assert_eq!(axis(&unconfigured.placement, &plain), (false, true));

    for (directive, arrow, expected) in [
        ("left to right direction", "-->", (false, true)),
        ("top to bottom direction", "-->", (true, false)),
        ("", "-right->", (false, true)),
    ] {
        let source =
            format!("@startuml\n{directive}\ncomponent Catalog\nCatalog {arrow} Search\n@enduml\n");
        let (_, block) = analyze(&source);
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        assert_eq!(axis(placement(&prepared), view(&prepared)), expected);
    }
}

#[test]
fn plantuml_aligns_stereotypes_and_each_title_line_inside_the_card() {
    use diagrs::structural::LabelAlignment;

    let source = r#"@startuml
component "Short\nMuch longer title" as API <<service>>
@enduml"#;
    let mut app = Application::new();
    let font = font();
    app.register_pipeline(structural_pipeline(font.clone()))
        .unwrap();
    let presenter = StructuralPresenter::new(font.clone());
    for (style, alignment) in [
        ("", LabelAlignment::Center),
        ("skinparam defaultTextAlignment left", LabelAlignment::Left),
        (
            "skinparam defaultTextAlignment right",
            LabelAlignment::Right,
        ),
        (
            "<style>\ncomponentDiagram {\ncomponent {\nHorizontalAlignment left\n}\n}\n</style>",
            LabelAlignment::Left,
        ),
    ] {
        let (_, block) = analyze(&source.replace("@startuml", &format!("@startuml\n{style}")));
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let view = view(&prepared);
        let measured = presenter.measure(view);
        let node = &measured.nodes[0];
        assert_eq!(node.label_alignment, alignment);
        let placed = &placement(&prepared).nodes[&node.id];
        let available = placed.bounds.size.width - LABEL_INSET - node.label_right_inset();
        for (origin, label) in placed.labels.iter().zip(&node.labels) {
            assert!(
                (origin.x
                    - placed.bounds.origin.x
                    - LABEL_INSET
                    - alignment.offset(available, label.size.width))
                .abs()
                    < 1e-6
            );
        }
        let title = node
            .labels
            .iter()
            .find_map(|band| match &band.content {
                LabelContent::Text(text, _) if text.lines[0].text == "Short" => Some(text),
                _ => None,
            })
            .unwrap();
        let [first, second] = title.lines.as_slice() else {
            panic!("expected two title lines")
        };
        assert!(first.width < second.width);
        let glyph_start = |path: &[PathCommand]| match path[0] {
            PathCommand::Move(point) => point,
            _ => panic!("missing glyph path"),
        };
        let plain = font.measure("Short", view.nodes[0].style.font_size, f64::INFINITY);
        let distance = glyph_start(&first.outline).x - glyph_start(&plain.lines[0].outline).x;
        assert!((distance - alignment.offset(title.size.width, first.width)).abs() < 1e-6);
    }
}

#[test]
fn structural_edge_labels_have_clearance_and_only_authored_backing() {
    let source = include_str!("../../plantuml-baseline/cases/m6-theme-component/input.puml");
    let app = elk_app(font());
    for (rules, expected) in [
        ("skinparam BackgroundColor #aabbcc", None),
        ("skinparam ArrowBackgroundColor #ffcc77", Some(Color(255, 204, 119))),
        ("skinparam ArrowBackgroundColor #ffcc77\n<style>\ncomponentDiagram {\narrow {\nBackgroundColor transparent\n}\n}\n</style>", None),
    ] {
        let (_, block) = analyze(&source.replace("@startuml", &format!("@startuml\n{rules}")));
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let placed = placement(&prepared);
        let view = view(&prepared);
        for edge in &view.edges {
            let route = &placed.edges[&edge.id].route;
            match edge.label.as_deref() {
                Some("record") => {
                    assert_eq!(route.len(), 2);
                    assert_eq!(route[0].x, route[1].x);
                }
                Some("authorize payment") => {
                    assert_eq!(route.len(), 2);
                    assert_eq!(route[0].x, route[1].x);
                    assert!(placed.size.width < 225.0, "the label fits the compact viewport");
                }
                _ => panic!("unexpected edge"),
            }
            let item = prepared.scene.items.iter().find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. } if item.occurrence == Some(edge.id) => Some((*origin, text)),
                _ => None,
            }).unwrap();
            let backing = prepared.scene.items.iter().find_map(|item| match item.paint {
                Paint::Box { fill, .. } if item.occurrence == Some(edge.id) => Some(fill),
                _ => None,
            });
            assert_eq!(backing, expected);
            let max = item.0.offset(Point { x: item.1.size.width, y: item.1.size.height });
            for container in view.nodes.iter().filter(|node| {
                view.nodes.iter().any(|child| child.parent == Some(node.id))
            }) {
                let bounds = placed.nodes[&container.id].bounds;
                let right = bounds.origin.x + bounds.size.width;
                let bottom = bounds.origin.y + bounds.size.height;
                let crosses_vertical = max.y > bounds.origin.y && item.0.y < bottom
                    && [bounds.origin.x, right].iter().any(|&x| item.0.x < x && x < max.x);
                let crosses_horizontal = max.x > bounds.origin.x && item.0.x < right
                    && [bounds.origin.y, bottom].iter().any(|&y| item.0.y < y && y < max.y);
                assert!(!crosses_vertical && !crosses_horizontal, "edge label crosses a container border");
            }
            for geom in placed.edges.values() {
                for segment in geom.route.windows(2) {
                    let [a, b] = [segment[0], segment[1]];
                    assert!(a.x.max(b.x) + 0.5 <= item.0.x || a.x.min(b.x) - 0.5 >= max.x
                            || a.y.max(b.y) + 0.5 <= item.0.y || a.y.min(b.y) - 0.5 >= max.y,
                            "edge label intersects a shaft: {:?}", edge.label);
                }
            }
        }
    }
}

#[test]
fn structural_callout_clears_an_interface_label() {
    let source = r#"@startuml
component A
interface "A fairly long interface label" as I
A --> I
note right of I
  Note here
end note
@enduml"#;
    let (_, block) = analyze(source);
    let mut app = Application::new();
    app.register_pipeline(structural_pipeline(font())).unwrap();
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let (label_end, owner) = prepared
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Text { origin, text, .. }
                if text.lines[0].text == "A fairly long interface label" =>
            {
                Some((origin.x + text.size.width, item.occurrence))
            }
            _ => None,
        })
        .unwrap();
    assert!(prepared.scene.items.iter().any(|item| matches!(
        item.paint,
        Paint::Path { ref commands, fill: Some(Color(255, 249, 218)), .. }
            if item.occurrence == owner && matches!(
                commands.first(),
                Some(PathCommand::Move(origin)) if origin.x > label_end
            )
    )));
}

#[test]
fn linked_component_preserves_centered_multiline_title() {
    let source = r#"@startuml
component "X\nMuch longer title" as API [[https://example.invalid/ Guide]]
@enduml"#;
    let (_, block) = analyze(source);
    let mut app = Application::new();
    app.register_pipeline(structural_pipeline(font())).unwrap();
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let items = prepared
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Link { items, .. } => Some(items),
            _ => None,
        })
        .unwrap();
    assert!(items
        .iter()
        .any(|item| matches!(item.paint, Paint::Box { .. })));
    let text = items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Text { text, .. } => Some(text),
            _ => None,
        })
        .expect("linked card contains its title");
    let [first, second] = text.lines.as_slice() else {
        panic!("expected two title lines");
    };
    let unaligned = font().measure(
        &first.text,
        view(&prepared).nodes[0].style.font_size,
        f64::INFINITY,
    );
    let first_x = |line: &diagrs::graphics::TextLine| match line.outline[0] {
        PathCommand::Move(point) => point.x,
        _ => panic!("missing glyph outline"),
    };
    let offset = (second.width - first.width) / 2.0;
    assert!(offset > 0.0);
    assert!((first_x(first) - first_x(&unaligned.lines[0]) - offset).abs() < 1e-6);
}

#[test]
fn interface_label_sprites_blend_with_the_surface_behind_the_label() {
    let source = r#"@startuml
skinparam InterfaceBackgroundColor red
skinparam BackgroundColor #eeeeee
skinparam PackageBackgroundColor #ffeeaa
sprite $mark [1x1/16] {
8
}
interface "<$mark> API" as I
component A
A --> I
@enduml"#;
    let mut app = Application::new();
    app.register_pipeline(structural_pipeline(font())).unwrap();
    let nested = source.replace(
        r#"interface "<$mark> API" as I"#,
        "package Services {\ninterface \"<$mark> API\" as I\n}",
    );
    for (source, surface) in [
        (source, [238, 238, 238]),
        (nested.as_str(), [255, 238, 170]),
    ] {
        let (_, block) = analyze(source);
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let pixel = prepared
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Group { items, .. } => items.iter().find_map(|part| match part.paint {
                    Paint::Path {
                        fill: Some(color),
                        stroke: None,
                        ..
                    } => Some(color),
                    _ => None,
                }),
                _ => None,
            })
            .unwrap();
        let blend = |ink: u16, bg: u16| ((8 * ink + 7 * bg + 7) / 15) as u8;
        let [r, g, b] = surface;
        assert_eq!(pixel, Color(blend(30, r), blend(42, g), blend(57, b)));
    }
}

#[test]
fn compound_layers_stay_compact_and_rank_spacing_remains_overridable() {
    let source = include_str!("../../plantuml-baseline/cases/nested-packages/input.puml");
    let (_, block) = analyze(source);
    let app = elk_app(font());
    let compact = app.prepare(&block, RenderOptions::default()).unwrap();
    let larger_gap = app
        .prepare(
            &block,
            RenderOptions {
                layout: LayoutOptions {
                    rank_spacing: Some(52.0),
                    ..LayoutOptions::default()
                },
                ..RenderOptions::default()
            },
        )
        .unwrap();
    assert!(compact.scene.size.width <= 250.0 && compact.scene.size.height <= 400.0);
    assert!(larger_gap.scene.size.height > compact.scene.size.height + 80.0);

    let graph = placement(&compact);
    let route = &graph.edges[&view(&compact).edges[0].id];
    let edge = &view(&compact).edges[0];
    assert!(graph.nodes[&edge.from].bounds.origin.y < graph.nodes[&edge.to].bounds.origin.y);
    assert!(route
        .route
        .windows(2)
        .all(|pair| (pair[0].x - pair[1].x).abs() < 1e-5 || (pair[0].y - pair[1].y).abs() < 1e-5));
}

const ROUTE_EPS: f64 = 1e-5;

fn normalized_shaft(route: &[Point]) -> Vec<Point> {
    let mut points: Vec<Point> = Vec::new();
    let near = |a: f64, b: f64| (a - b).abs() <= ROUTE_EPS;
    let continues = |a: f64, b: f64, c: f64| {
        (a <= b + ROUTE_EPS && b <= c + ROUTE_EPS) || (a >= b - ROUTE_EPS && b >= c - ROUTE_EPS)
    };
    for &point in route {
        match points.as_slice() {
            [.., last] if near(last.x, point.x) && near(last.y, point.y) => continue,
            [.., a, b]
                if (near(a.x, b.x) && near(a.x, point.x) && continues(a.y, b.y, point.y))
                    || (near(a.y, b.y) && near(a.y, point.y) && continues(a.x, b.x, point.x)) =>
            {
                *points.last_mut().unwrap() = point;
            }
            _ => points.push(point),
        }
    }
    points
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ShaftMeeting {
    Crossing,
    Contact,
    SharedTerminal,
    Overlap,
}

fn shaft_meetings(graph: &PlacedGraph) -> Vec<([OccurrenceId; 2], Point, ShaftMeeting)> {
    let mut routes: Vec<_> = graph
        .edges
        .iter()
        .map(|(&id, edge)| (id, normalized_shaft(&edge.route)))
        .collect();
    routes.sort_by_key(|(id, _)| *id);
    let mut meetings: Vec<([OccurrenceId; 2], Point, ShaftMeeting)> = Vec::new();
    let near =
        |a: Point, b: Point| (a.x - b.x).abs() <= ROUTE_EPS && (a.y - b.y).abs() <= ROUTE_EPS;
    let inside = |start: f64, end: f64, at: f64| {
        start.min(end) + ROUTE_EPS < at && at < start.max(end) - ROUTE_EPS
    };
    let is_terminal = |route: &[Point], at| near(route[0], at) || near(route[route.len() - 1], at);
    let intersection =
        |a: f64, b: f64, c: f64, d: f64| (a.min(b).max(c.min(d)), a.max(b).min(c.max(d)));
    let vertical = |p: &[Point]| (p[0].x - p[1].x).abs() <= ROUTE_EPS;
    let horizontal = |p: &[Point]| (p[0].y - p[1].y).abs() <= ROUTE_EPS;
    for (index, (id, route)) in routes.iter().enumerate() {
        for (next, other) in &routes[index + 1..] {
            for along in route.windows(2) {
                for across in other.windows(2) {
                    let [a, b, c, d] = [along[0], along[1], across[0], across[1]];
                    let (x0, x1) = intersection(a.x, b.x, c.x, d.x);
                    let (y0, y1) = intersection(a.y, b.y, c.y, d.y);
                    if x0 > x1 + ROUTE_EPS || y0 > y1 + ROUTE_EPS {
                        continue;
                    }
                    let at = Point {
                        x: (x0 + x1) / 2.0,
                        y: (y0 + y1) / 2.0,
                    };
                    let is_crossing = |vert: &[Point], horiz: &[Point]| {
                        vertical(vert)
                            && horizontal(horiz)
                            && inside(vert[0].y, vert[1].y, at.y)
                            && inside(horiz[0].x, horiz[1].x, at.x)
                    };
                    let kind = if is_crossing(along, across) || is_crossing(across, along) {
                        ShaftMeeting::Crossing
                    } else if (vertical(along) && vertical(across) && y1 - y0 > ROUTE_EPS)
                        || (horizontal(along) && horizontal(across) && x1 - x0 > ROUTE_EPS)
                    {
                        ShaftMeeting::Overlap
                    } else if is_terminal(route, at) && is_terminal(other, at) {
                        ShaftMeeting::SharedTerminal
                    } else {
                        ShaftMeeting::Contact
                    };
                    let ids = [*id, *next];
                    if !meetings.iter().any(|(pair, point, previous)| {
                        *pair == ids && *previous == kind && near(*point, at)
                    }) {
                        meetings.push((ids, at, kind));
                    }
                }
            }
        }
    }
    meetings
}

#[test]
fn shaft_crossings_count_distinct_intersections_and_exclude_contacts() {
    let mut placed = PlacedGraph::default();
    for (id, polyline) in [
        (
            1,
            vec![
                (0.0, 0.0),
                (3.0, 0.0),
                (3.0 + ROUTE_EPS / 2.0, 0.0),
                (10.0, 0.0),
            ],
        ),
        (2, vec![(3.0, -4.0), (3.0, 4.0), (7.0, 4.0), (7.0, -4.0)]),
        (3, vec![(0.0, 0.0), (0.0, 4.0)]), // Shared terminal.
        (4, vec![(9.0, -4.0), (9.0, -ROUTE_EPS / 2.0)]), // T contact within EPS.
        (5, vec![(8.0, 0.0), (10.0, 0.0)]), // Overlap.
    ] {
        placed.edges.insert(
            OccurrenceId(id),
            PlacedEdge {
                label: None,
                route: polyline.into_iter().map(|(x, y)| Point { x, y }).collect(),
            },
        );
    }
    let meetings = shaft_meetings(&placed);
    let crossings: Vec<_> = meetings
        .iter()
        .filter_map(|&(ids, at, kind)| (kind == ShaftMeeting::Crossing).then_some((ids, at)))
        .collect();
    assert_eq!(
        crossings,
        [
            ([OccurrenceId(1), OccurrenceId(2)], Point { x: 3.0, y: 0.0 }),
            ([OccurrenceId(1), OccurrenceId(2)], Point { x: 7.0, y: 0.0 }),
        ]
    );
    for (edge, expected) in [
        (3, ShaftMeeting::SharedTerminal),
        (4, ShaftMeeting::Contact),
        (5, ShaftMeeting::Overlap),
    ] {
        assert!(meetings.iter().any(|&(ids, _, kind)| ids
            == [OccurrenceId(1), OccurrenceId(edge)]
            && kind == expected));
    }
}

#[test]
fn dense_architecture_routes_clear_cards_and_headings_without_shared_strokes() {
    // Keep the established route length limits and account for the measured
    // Language Service → Parser detour.
    let budgets = [
        (2, 509.5),
        (2, 1021.7),
        (0, 1153.9), // LSP → Language Service
        (2, 1060.3),
        (2, 719.2),
        (2, 754.9), // Preprocessor → Parser
        (6, 614.8), // Language Service → Parser
        (0, 154.7),
        (2, 754.1), // Diagnostics + Theme → Renderer
        (0, 22.0),
        (0, 22.0),
        (0, 22.0),
        (0, 115.2),
    ];
    let source = SourceFile::new(
        "architecture.puml",
        include_str!("../../plantuml-baseline/cases/project-puml-architecture/input.puml"),
    );
    let block = diagrs::plantuml::Document::scan(&source)
        .expand(0, &|_: &std::path::Path, _: &std::path::Path| None)
        .unwrap()
        .analyze();
    block.validate_strict().unwrap();
    let presenter = StructuralPresenter::new(font());
    let structural = presenter.view_with_source(block.model::<Structural>().unwrap(), &block);
    let measured = presenter.measure(&structural);
    let placed = Elk::default()
        .place(&measured, LayoutOptions::default())
        .unwrap()
        .placement;
    assert_eq!(placed.edges.len(), budgets.len());
    let edge_name = |id| {
        let edge = structural.edges.iter().find(|edge| edge.id == id).unwrap();
        let name = |id| {
            structural
                .nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap()
                .labels
                .join(" ")
        };
        format!("{} → {}", name(edge.from), name(edge.to))
    };
    let meetings = shaft_meetings(&placed);
    let report: Vec<_> = meetings
        .iter()
        .map(|([a, b], point, kind)| {
            format!(
                "{kind:?}: {} × {} at ({:.2}, {:.2})",
                edge_name(*a),
                edge_name(*b),
                point.x,
                point.y
            )
        })
        .collect();
    assert!(
        report.is_empty(),
        "shaft intersections:\n{}",
        report.join("\n")
    );

    let mut total_bends = 0;
    let mut total_length = 0.0;
    let mut budget_failures = Vec::new();
    for (edge, (bend_budget, length_budget)) in measured.edges.iter().zip(budgets) {
        let route = &placed.edges[&edge.id].route;
        let from = placed.nodes[&edge.from].bounds;
        let to = placed.nodes[&edge.to].bounds;
        assert!((route[0].y - from.origin.y - from.size.height).abs() < 1e-5);
        assert!((route.last().unwrap().y - to.origin.y).abs() < 1e-5);

        let mut length = 0.0;
        let mut segments = Vec::new();
        let mut directions = Vec::new();
        for pair in route.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            assert!(dx.abs() < 1e-5 || dy.abs() < 1e-5);
            if dx.abs() + dy.abs() < 1e-5 {
                continue;
            }
            length += dx.abs() + dy.abs();
            directions.push(if dx.abs() > dy.abs() {
                (true, dx.is_sign_positive())
            } else {
                (false, dy.is_sign_positive())
            });
            for node in &measured.nodes {
                let placed_node = &placed.nodes[&node.id];
                let intersects = |rect: Rect| {
                    a.x.max(b.x) > rect.origin.x + 1e-5
                        && a.x.min(b.x) < rect.origin.x + rect.size.width - 1e-5
                        && a.y.max(b.y) > rect.origin.y + 1e-5
                        && a.y.min(b.y) < rect.origin.y + rect.size.height - 1e-5
                };
                if measured
                    .nodes
                    .iter()
                    .any(|child| child.parent == Some(node.id))
                {
                    for (&origin, label) in placed_node.labels.iter().zip(&node.labels) {
                        assert!(
                            !intersects(Rect {
                                origin,
                                size: label.size
                            }),
                            "route {:?} enters a package heading",
                            edge.id
                        );
                    }
                } else if node.id != edge.from && node.id != edge.to {
                    assert!(
                        !intersects(placed_node.bounds),
                        "route {:?} enters an unrelated card",
                        edge.id
                    );
                }
            }
            segments.push((a, b));
        }
        let overlap =
            |a: f64, b: f64, c: f64, d: f64| a.max(b).min(c.max(d)) - a.min(b).max(c.min(d));
        for (index, &(a, b)) in segments.iter().enumerate() {
            for &(c, d) in &segments[..index] {
                if (a.x - b.x).abs() < 1e-5 && (c.x - d.x).abs() < 1e-5 && (a.x - c.x).abs() < 1e-5
                {
                    assert!(overlap(a.y, b.y, c.y, d.y) < 1e-5);
                }
                if (a.y - b.y).abs() < 1e-5 && (c.y - d.y).abs() < 1e-5 && (a.y - c.y).abs() < 1e-5
                {
                    assert!(overlap(a.x, b.x, c.x, d.x) < 1e-5);
                }
            }
        }
        let bends = directions
            .windows(2)
            .filter(|pair| pair[0].0 != pair[1].0)
            .count();
        assert!(directions
            .windows(2)
            .all(|pair| pair[0].0 != pair[1].0 || pair[0].1 == pair[1].1));
        if bends > bend_budget || length > length_budget + 0.1 {
            budget_failures.push(format!(
                "{} has {bends} bends and {length:.1} px",
                edge_name(edge.id)
            ));
        }
        total_bends += bends;
        total_length += length;
    }
    assert!(
        budget_failures.is_empty() && total_bends <= 12 && total_length < 2400.0,
        "{total_bends} bends, {total_length:.1} px total, routes beyond budget: {budget_failures:?}"
    );

    let scene = presenter.paint_measured(&structural, &measured, &placed);
    assert!(
        !scene.items.iter().any(|item| matches!(
            item.paint,
            Paint::Path {
                fill: Some(_),
                stroke: None,
                ..
            }
        )),
        "crossings between unrelated edges must not create junction markers"
    );
}

#[test]
fn implicit_alignment_keeps_finalized_channels_distinct() {
    // Moving an implicit attachment during the grid search can change the
    // congestion costs enough for N0 → N2 and N0 → N5 to share a shaft.
    let (_, block) = analyze(
        r#"@startuml
package Alpha {
  component "BannerBannerBanner 0" as N0
  component "BannerBannerBanner 1" as N1
  component "Banner 2" as N2
}
package Beta {
  component "Banner 3" as N3
  component "Banner 4" as N4
  component "BannerBannerBannerBanner 5" as N5
}
N0 --> N1
N0 --> N4
N0 --> N2
N0 --> N5
N1 --> N3
N2 --> N4
N1 --> N2
@enduml"#,
    );
    let mut app = Application::new();
    app.register_pipeline(structural_pipeline(font())).unwrap();
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let edges = &view(&prepared).edges;
    let placed = placement(&prepared);
    let first = &placed.edges[&edges[2].id].route;
    let second = &placed.edges[&edges[3].id].route;
    for pair in first.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        for pair in second.windows(2) {
            let [c, d] = [pair[0], pair[1]];
            let near = |x: f64, y: f64| (x - y).abs() < 1e-5;
            if near(a.y, b.y) && near(c.y, d.y) && near(a.y, c.y) {
                let overlap = a.x.max(b.x).min(c.x.max(d.x)) - a.x.min(b.x).max(c.x.min(d.x));
                assert!(
                    overlap < 1e-5,
                    "distinct destinations share a horizontal shaft"
                );
            }
        }
    }
}

#[test]
fn nested_hierarchical_port_order_failure_preserves_edges_on_retry() {
    // Layer Sweep fails on this mix of edges from nested groups to outside
    // interfaces and back into another nested group.
    let (_, block) = analyze(
        r#"@startuml
component A
package B {
  component C
  package D {
    component E
  }
  package F {
    component G
    component H
    component I
  }
  component J
}
package K {
  package L {
    component M
  }
}
package N {
  package O {
    component P
  }
  component Q
}
interface R
interface S
interface T
interface U
M --> G
M --> H
M --> I
C --> S
D --> T
F --> T
E --> U
C --> P
D --> P
F --> P
@enduml"#,
    );
    let app = elk_app(font());
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    assert_eq!(prepared.warnings.len(), 1);
    assert!(prepared.warnings[0].message.contains("hierarchical ports"));
    let placed = placement(&prepared);
    assert_eq!(placed.edges.len(), 10);
    for edge in &view(&prepared).edges {
        let geometry = &placed.edges[&edge.id];
        assert!(geometry.route.len() >= 2, "{:?}", edge.id);
        for pair in geometry.route.windows(2) {
            assert!(
                (pair[0].x - pair[1].x).abs() <= ROUTE_EPS
                    || (pair[0].y - pair[1].y).abs() <= ROUTE_EPS,
                "{:?}",
                edge.id
            );
        }
    }
}

#[test]
fn structural_glyph_sizes_and_centered_bottom_labels_hold_in_both_flows() {
    for orientation in ["", "left to right direction\n"] {
        for (kind, width, height) in [
            ("actor", 26.0, 58.0),
            ("interface", 16.0, 16.0),
            ("circle", 16.0, 16.0),
            ("boundary", 41.0, 24.0),
            ("entity", 24.0, 24.0),
            ("control", 24.0, 24.0),
        ] {
            let input = format!("@startuml\n{orientation}component \"Anchor\" as A\n{kind} \"Inventory item\" as X\nA --> X\n@enduml");
            let (_, block) = analyze(&input);
            let mut app = Application::new();
            app.register_pipeline(structural_pipeline(font())).unwrap();
            let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
            let node = view(&prepared)
                .nodes
                .iter()
                .find(|node| node.labels == ["Inventory item"])
                .unwrap();
            let geometry = &placement(&prepared).nodes[&node.id];
            assert_eq!(geometry.bounds.size, Size { width, height }, "{kind}");
            let label_width = font()
                .measure(
                    "Inventory item",
                    node.style.font_size,
                    node.style.wrap_width,
                )
                .size
                .width;
            let center = geometry.bounds.origin.x + width / 2.0;
            assert!(
                (geometry.labels[0].x + label_width / 2.0 - center).abs() < 0.0001,
                "{kind}"
            );
            assert!(
                geometry.labels[0].y > geometry.bounds.origin.y + height,
                "{kind}"
            );
        }
    }
}

#[test]
fn package_tab_and_sheet_contours_are_distinct_in_the_export() {
    for kind in ["package", "collections", "stack"] {
        let (_, block) = analyze(&format!(
            "@startuml\ncomponent \"Anchor\" as A\n{kind} \"Inventory item\" as X #a12966\nA --> X\n@enduml"
        ));
        let mut app = Application::new();
        app.register_pipeline(structural_pipeline(font())).unwrap();
        let result = app.render(&block, None, &Svg).unwrap();
        let svg = std::str::from_utf8(&result.artifact.bytes).unwrap();
        let doc = roxmltree::Document::parse(svg).unwrap();
        let fills: Vec<_> = doc
            .descendants()
            .filter(|node| node.attribute("fill") == Some("#a12966"))
            .collect();
        match kind {
            "package" => {
                assert!(
                    svg.contains("<title>X</title>")
                        && svg.contains("<title>Inventory item</title>")
                );
                assert_eq!(fills[0].attribute("d").unwrap().matches('L').count(), 5);
            }
            "collections" => {
                assert_eq!(fills.len(), 2);
                assert_ne!(fills[0].attribute("d"), fills[1].attribute("d"));
            }
            "stack" => {
                assert_eq!(fills.len(), 1);
                assert!(fills[0]
                    .attribute("stroke")
                    .is_none_or(|value| value == "none"));
                assert!(doc.descendants().any(|node| {
                    let path = node.attribute("d").unwrap_or_default();
                    node.attribute("stroke").is_some()
                        && path.matches('Q').count() == 4
                        && !path.ends_with('Z')
                }));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn socket_links_preserve_the_interface_endpoint_and_render_open_arcs() {
    let (source, block) = analyze(
        "@startuml\ncomponent Service\ninterface Work\nService --( Work\nWork )-- Service\n@enduml",
    );
    let model = block.model::<Structural>().unwrap();
    let app = elk_app(font());
    let output = app.render(&block, None, &Svg).unwrap();
    for (index, edge) in view(&output).edges.iter().enumerate() {
        let relation = &model.relations()[index];
        assert_eq!(relation.kind, diagrs::structural::RelationKind::Link);
        assert_eq!(edge.sockets.from, index == 1);
        assert_eq!(edge.sockets.to, index == 0);
        assert!(source
            .slice(relation.origin.location())
            .unwrap()
            .contains(if index == 0 { "--(" } else { ")--" }));
        let path = output
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Path {
                    commands,
                    fill: None,
                    ..
                } if item.occurrence == Some(edge.id) => Some(commands),
                _ => None,
            })
            .unwrap();
        let split = path.len() - 3;
        let stem = if edge.sockets.from {
            path[0]
        } else {
            path[split - 1]
        };
        let (PathCommand::Move(_) | PathCommand::Line(_)) = stem else {
            panic!("no stem")
        };
        let stem = match stem {
            PathCommand::Move(point) | PathCommand::Line(point) => point,
            _ => unreachable!(),
        };
        assert!(matches!(path[split], PathCommand::Move(_)));
        assert!(matches!(path[split + 1], PathCommand::Cubic(_, _, end) if end == stem));
        assert!(matches!(path[split + 2], PathCommand::Cubic(..)));
    }
}

#[test]
fn bottom_exiting_glyph_stems_clear_their_external_labels() {
    for kind in ["interface", "actor"] {
        let (_, block) = analyze(&format!(
            "@startuml\ncomponent Sink\n{kind} \"External operator\" as X\nX -- Sink\n@enduml"
        ));
        let app = elk_app(font());
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let edge = &view(&prepared).edges[0];
        let geometry = placement(&prepared);
        let node = &geometry.nodes[&edge.from];
        let label = node.labels[0];
        let measured = font().measure("External operator", 14.0, 220.0).size;
        let rendered = prepared
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Path {
                    commands,
                    fill: None,
                    ..
                } if item.occurrence == Some(edge.id) => Some(
                    commands
                        .iter()
                        .filter_map(|command| match command {
                            PathCommand::Move(point) | PathCommand::Line(point) => Some(*point),
                            _ => None,
                        })
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            rendered[0].y,
            node.bounds.origin.y + node.bounds.size.height
        );
        assert!(
            rendered[0].x >= node.bounds.origin.x
                && rendered[0].x <= node.bounds.origin.x + node.bounds.size.width
        );
        let right = label.x + measured.width;
        let bottom = label.y + measured.height;
        for pair in rendered.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let above = a.y.max(b.y) <= label.y;
            let below = a.y.min(b.y) >= bottom;
            let aside = a.x.max(b.x) <= label.x || a.x.min(b.x) >= right;
            assert!(
                above || below || aside,
                "{kind}: {a:?} to {b:?} crosses the label"
            );
        }
    }
}

#[test]
fn elk_attached_notes_keep_side_target_and_semantic_inventory() {
    let (_, block) = analyze(
        r#"@startuml
left to right direction
component "API" as Api
note left of Api : On the left
note right of Api : On the right
@enduml"#,
    );
    let model = block.model::<Structural>().unwrap();
    assert_eq!(model.elements().len(), 1);
    assert!(model.relations().is_empty());

    let app = elk_app(font());
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let placed = placement(&prepared);
    assert_eq!(view.occurrences().count(), 1);
    assert_eq!(placed.nodes.len(), 1);
    assert!(placed.edges.is_empty());
    assert_eq!(placed.notes.len(), 2);

    let target = view.nodes[0].id;
    let card = placed.nodes[&target].bounds;
    let left = &placed.notes[&0];
    let right = &placed.notes[&1];
    assert!(left.bounds.origin.x + left.bounds.size.width < card.origin.x);
    assert!(right.bounds.origin.x > card.origin.x + card.size.width);
    assert!((left.leader[0].x - card.origin.x).abs() <= ROUTE_EPS);
    assert!((right.leader[0].x - card.origin.x - card.size.width).abs() <= ROUTE_EPS);
    for text in ["On the left", "On the right"] {
        let expected = prepared
            .scene
            .items
            .iter()
            .filter(|item| {
                item.occurrence == Some(target)
                    && matches!(&item.paint, Paint::Text { text: measured, .. }
                    if measured.lines.iter().any(|line| line.text == text))
            })
            .count();
        assert_eq!(expected, 1);
    }
}
