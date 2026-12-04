#![cfg(feature = "classic-layout")]

use diagrs::{
    compound_uml_pipeline,
    graphics::{
        ExportOptions, Exporter, Font, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput,
        OccurrenceId as Id, Presenter,
    },
    plantuml,
    state::{StateMachine, StateObject},
    structural::{
        presentation::{
            uml::{CompoundFamily, CompoundPresenter, Diagram},
            LabelContent, MeasuredGraph, PlacedGraph, Side, StructuralPresenter, View,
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
const OBJECT: &str = include_str!("../../plantuml-baseline/cases/m7p-object/input.puml");
const STATE: &str = include_str!("../../plantuml-baseline/cases/state-transitions/input.puml");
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

fn with_optional_native_graphviz<const N: usize>(
    engines: [&'static str; N],
) -> impl Iterator<Item = &'static str> {
    let enabled = std::env::var_os("DIAGRS_TEST_NATIVE_GRAPHVIZ").is_some();
    engines.into_iter().chain(enabled.then_some("graphviz"))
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
fn nested_plantuml_uses_rust_graphviz_and_honors_authored_elk() {
    let app = app();
    for input in [
        CHECKOUT, CLASSES, COMPONENTS, NO_PORTS, DEPLOYMENT, OBJECT, STATE,
    ] {
        let annotated = input.replacen("@startuml\n", "@startuml\n!pragma layout elk\n", 1);
        let ordinary = prepare(&app, input, None);
        let elk = prepare(&app, &annotated, None);
        assert_eq!(ordinary.engine, "graphviz-rust");
        assert_eq!(elk.engine, "elk");
        assert!(!placement(&ordinary).edge_curves.is_empty());
        assert!(placement(&elk).edge_curves.is_empty());
        let options = ExportOptions::default();
        assert_eq!(
            Svg.export(&prepare(&app, input, Some("elk")).scene, &options)
                .unwrap()
                .bytes,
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
fn larger_and_cyclic_graphs_use_the_same_default() {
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
    assert_eq!(prepare(&app, &chain(13), None).engine, "graphviz-rust");

    let cycle = "@startuml\n[A] --> [B]\n[B] --> [A]\n@enduml\n";
    let prepared = prepare(&app, cycle, None);
    assert_eq!(prepared.engine, "graphviz-rust");
    assert_eq!(placement(&prepared).edge_curves.len(), 2);
    assert!(prepared.automatic_fallback().is_none());
}

#[test]
fn rust_graphviz_layout_failure_reports_the_selected_engine() {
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
    let mut pipeline = compound_uml_pipeline::<StateMachine>(font());
    pipeline.register_engine("graphviz-rust", Fails);
    app.register_pipeline(pipeline).unwrap();
    for input in [FLAT_COMPONENT, STATE].into_iter().flat_map(|source| {
        [
            source.to_owned(),
            source.replacen(
                "@startuml\n",
                "@startuml\n!pragma layout graphviz-rust\n",
                1,
            ),
        ]
    }) {
        let source = SourceFile::new("failure.puml", input);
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
        if blocks[0].engine_request().is_some() {
            assert!(source
                .slice(&error.source)
                .unwrap()
                .contains("!pragma layout graphviz-rust"));
        } else {
            assert_eq!(error.source, error.block);
        }
    }
}

#[test]
fn wide_styled_components_report_the_png_limit_and_allow_explicit_remedies() {
    let app = app();
    let source = SourceFile::new(
        "wide.puml",
        include_str!("../fixtures/classic-layout/wide-styled.puml"),
    );
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();

    let svg = app.render(block, None, &Svg).unwrap();
    assert_eq!(svg.engine, "graphviz-rust");
    let export = Png::default();
    let error = app.render(block, None, &export).err().unwrap();
    assert!(
        matches!(error.kind, RenderErrorKind::Export(error) if error.0.contains("raster limit"))
    );

    let scaled = app
        .render_with_options(
            block,
            RenderOptions::default(),
            &export,
            &ExportOptions {
                scale: 0.25,
                ..ExportOptions::default()
            },
        )
        .unwrap();
    assert_eq!(scaled.engine, "graphviz-rust");
    assert_eq!(
        app.render(block, Some("elk"), &export).unwrap().engine,
        "elk"
    );
}

#[test]
fn annotated_graphviz_retains_node_and_relationship_notes() {
    let app = app();
    let input = include_str!("../fixtures/classic-layout/annotated.puml");
    let prepared = prepare(&app, input, None);
    assert_eq!(prepared.engine, "graphviz-rust");
    let graph = compound::<Class>(&prepared);
    assert_eq!(graph.annotations.len(), 2);

    let options = ExportOptions::default();
    let svg = Svg.export(&prepared.scene, &options).unwrap();
    let text = std::str::from_utf8(&svg.bytes).unwrap();
    assert!(text.contains("<title>Check quantity</title>"));
    assert!(text.contains("<title>Record transfer</title>"));
    assert!(Png::default()
        .export(&prepared.scene, &options)
        .unwrap()
        .bytes
        .starts_with(b"\x89PNG\r\n\x1a\n"));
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
        let dot = if engine == "graphviz-rust" {
            prepare(&app, input, None)
        } else {
            prepare(&app, &annotated, Some(engine))
        };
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
                        let measured = graph.nodes.iter().find(|node| node.id == id).unwrap();
                        let node = &placed.nodes[&id];
                        let below_caption =
                            measured.caption_anchor
                                && node.labels.iter().zip(&measured.labels).all(
                                    |(origin, label)| point.y + 0.1 >= origin.y + label.size.height,
                                );
                        assert!(
                            contains(node.bounds, point) || below_caption,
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

#[test]
fn rust_graphviz_preserves_state_occurrences_and_anchors() {
    graphviz_preserves_state_occurrences_and_anchors("graphviz-rust");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
#[ignore = "requires a host Graphviz 13+ installation and plugins"]
fn native_graphviz_preserves_state_occurrences_and_anchors() {
    graphviz_preserves_state_occurrences_and_anchors("graphviz");
}

fn graphviz_preserves_state_occurrences_and_anchors(engine: &str) {
    let app = app();
    let nested = include_str!("../fixtures/classic-layout/state-nested.puml");
    let explicit = nested.replacen(
        "@startuml\n",
        &format!("@startuml\n!pragma layout {engine}\n"),
        1,
    );
    let dot = prepare(&app, &explicit, None);
    assert_eq!(dot.engine, engine);
    assert_eq!(prepare(&app, &explicit, Some("elk")).engine, "elk");
    let elk = prepare(&app, nested, Some("elk"));
    let view = dot.view::<Diagram<StateObject>>().unwrap();
    let elk_view = elk.view::<Diagram<StateObject>>().unwrap();
    let measured = compound::<StateMachine>(&dot);
    let placed = placement(&dot);
    assert_eq!(placed.nodes.len(), measured.nodes.len());
    assert_eq!(placed.edges.len(), measured.edges.len());
    assert_eq!(placed.edge_curves.len(), measured.edges.len());
    for node in &measured.nodes {
        assert_eq!(view.object(node.id), elk_view.object(node.id));
        if let Some(parent) = node.parent {
            let outer = placed.nodes[&parent].bounds;
            let inner = placed.nodes[&node.id].bounds;
            assert!(contains(outer, inner.origin));
            assert!(contains(
                outer,
                inner.origin.offset(Point {
                    x: inner.size.width,
                    y: inner.size.height
                })
            ));
        }
    }
    for edge in &measured.edges {
        assert_eq!(view.object(edge.id), elk_view.object(edge.id));
        let geometry = &placed.edges[&edge.id];
        let from = placed.nodes[&edge.from].bounds;
        let to = placed.nodes[&edge.to].bounds;
        assert!(contains(from, geometry.route[0]));
        assert!(contains(to, *geometry.route.last().unwrap()));
        if edge.from == edge.to {
            assert!(geometry.route.iter().any(|point| !contains(from, *point)));
        } else {
            assert!((geometry.route[0].y - from.origin.y - from.size.height).abs() < 0.8);
            assert!((geometry.route.last().unwrap().y - to.origin.y).abs() < 0.8);
        }
        if let Some(label) = &edge.label {
            let origin = geometry.label.unwrap();
            let text = Rect {
                origin,
                size: label.size,
            };
            let overlaps = |bounds: Rect| {
                text.origin.x < bounds.origin.x + bounds.size.width - 0.8
                    && text.origin.x + text.size.width > bounds.origin.x + 0.8
                    && text.origin.y < bounds.origin.y + bounds.size.height - 0.8
                    && text.origin.y + text.size.height > bounds.origin.y + 0.8
            };
            for node in measured
                .nodes
                .iter()
                .filter(|node| !measured.compound_terminals.contains_key(&node.id))
            {
                assert!(
                    !overlaps(placed.nodes[&node.id].bounds),
                    "{:?} overlaps {:?}",
                    edge.id,
                    node.id
                );
            }
        }
    }

    let sideways = prepare(
        &app,
        include_str!("../fixtures/classic-layout/state-sideways.puml"),
        Some(engine),
    );
    let measured = compound::<StateMachine>(&sideways);
    let placed = placement(&sideways);
    let bounds = |id: Id| placed.nodes[&id].bounds;
    let [start, horizontal, vertical, end] = measured.edges.as_slice() else {
        panic!("expected four State transitions")
    };
    for edge in [start, horizontal, end] {
        assert!(bounds(edge.to).origin.x > bounds(edge.from).origin.x);
    }
    assert!(bounds(vertical.to).origin.y > bounds(vertical.from).origin.y);
    assert!((bounds(vertical.to).origin.x - bounds(vertical.from).origin.x).abs() < 25.0);
    let shaft = &placed.edges[&vertical.id];
    let label = Rect {
        origin: shaft.label.unwrap(),
        size: vertical.label.as_ref().unwrap().size,
    };
    assert!(shaft.route.iter().all(|&point| !contains(label, point)));

    for orientation in ["", "left to right direction"] {
        let input = format!(
            "@startuml\n{orientation}\nstate Alpha\nstate Beta\nAlpha <--- Beta : retry\n@enduml\n"
        );
        let reverse = prepare(&app, &input, Some(engine));
        let measured = compound::<StateMachine>(&reverse);
        let edge = &measured.edges[0];
        assert_eq!(name(&measured, edge.from), "Beta");
        assert_eq!(name(&measured, edge.to), "Alpha");
        let placed = placement(&reverse);
        let source = placed.nodes[&edge.from].bounds;
        let target = placed.nodes[&edge.to].bounds;
        let route = &placed.edges[&edge.id].route;
        assert!(contains(source, route[0]));
        assert!(contains(target, *route.last().unwrap()));
        if orientation.is_empty() {
            assert!(target.origin.x < source.origin.x);
            assert!((target.origin.y - source.origin.y).abs() < 0.8);
        } else {
            assert!(target.origin.y < source.origin.y);
            let center_x = |bounds: Rect| bounds.origin.x + bounds.size.width / 2.0;
            assert!((center_x(target) - center_x(source)).abs() < 0.8);
        }
    }
}

#[test]
fn state_description_compartments_are_measured_before_either_layout() {
    let app = app();
    let source = include_str!("../fixtures/classic-layout/state-compartments.puml");
    for (pragma, engine) in [("", "graphviz-rust"), ("!pragma layout elk\n", "elk")] {
        let measure = |visibility| {
            let input = source.replacen(
                "@startuml\n",
                &format!("@startuml\n{pragma}{visibility}"),
                1,
            );
            let prepared = prepare(&app, &input, None);
            assert_eq!(prepared.engine, engine);
            let measured = compound::<StateMachine>(&prepared);
            (prepared, measured)
        };
        let (_, hidden) = measure("show empty description\nhide empty description\n");
        for directive in ["", "hide empty description\nshow empty description\n"] {
            let (prepared, measured) = measure(directive);
            let view = prepared.view::<Diagram<StateObject>>().unwrap();
            let placed = placement(&prepared);
            for title in [
                "Explicit",
                "Implicit",
                "Child",
                "Nested",
                "Populated",
                "Enclosure",
                "Annotated",
            ] {
                let node = measured
                    .nodes
                    .iter()
                    .find(|node| name(&measured, node.id) == title)
                    .unwrap();
                let hidden = hidden
                    .nodes
                    .iter()
                    .find(|node| name(&hidden, node.id) == title)
                    .unwrap();
                let empty = matches!(title, "Explicit" | "Implicit" | "Child" | "Nested");
                assert_eq!(
                    node.labels.len(),
                    hidden.labels.len() + usize::from(empty),
                    "{title}"
                );
                if empty {
                    let band = &node.labels[1];
                    assert!(band.size.height > 0.0);
                    assert_eq!(node.size.height, hidden.size.height + band.size.height);
                } else {
                    assert_eq!(node.size, hidden.size);
                }
                let bounds = placed.nodes[&node.id].bounds;
                let dividers = prepared
                    .scene
                    .items
                    .iter()
                    .filter_map(|item| {
                        if item.occurrence.and_then(|id| view.object(id)) != view.object(node.id) {
                            return None;
                        }
                        let Paint::Path { commands, .. } = &item.paint else {
                            return None;
                        };
                        let [PathCommand::Move(left), PathCommand::Line(right)] =
                            commands.as_slice()
                        else {
                            return None;
                        };
                        (left.y == right.y && left.x != right.x).then_some((*left, *right))
                    })
                    .collect::<Vec<_>>();
                let [(left, right)] = dividers.as_slice() else {
                    panic!("{engine} {title}: expected one compartment rule");
                };
                assert_eq!(left.x, bounds.origin.x);
                assert_eq!(right.x, bounds.origin.x + bounds.size.width);
                assert!(left.y > bounds.origin.y && left.y < bounds.origin.y + bounds.size.height);
            }
        }
    }
}

#[test]
fn graphviz_keeps_parallel_state_labels_out_of_compound_headers() {
    let source = include_str!("../fixtures/classic-layout/state-parallel.puml");
    let prepared = prepare(&app(), source, Some("graphviz-rust"));
    let measured = compound::<StateMachine>(&prepared);
    let placed = placement(&prepared);
    for edge in measured.edges.iter().filter(|edge| {
        measured.compound_terminals.contains_key(&edge.from)
            && measured.compound_terminals.contains_key(&edge.to)
    }) {
        let target = &placed.nodes[&edge.to];
        let label = placed.edges[&edge.id].label.unwrap();
        let size = edge.label.as_ref().unwrap().size;
        assert!(
            label.y + size.height <= target.bounds.origin.y
                || label.x + size.width <= target.bounds.origin.x
                || label.x >= target.bounds.origin.x + target.bounds.size.width,
            "external transition label overlaps the compound heading: {label:?}"
        );
    }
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

#[test]
fn conventional_tracks_keep_rank_axis_order_and_semantic_direction() {
    let source = include_str!("../fixtures/classic-layout/rank-tracks.puml");
    let app = app();
    for sideways in [false, true] {
        let input = if sideways {
            source.replacen("@startuml\n", "@startuml\nleft to right direction\n", 1)
        } else {
            source.to_owned()
        };
        let prepared = prepare(&app, &input, None);
        let graph = compound::<Class>(&prepared);
        let placed = placement(&prepared);
        let bounds = |label| {
            let node = graph
                .nodes
                .iter()
                .find(|node| name(&graph, node.id) == label)
                .unwrap();
            placed.nodes[&node.id].bounds
        };
        let center = |label| {
            let center = bounds(label);
            let x = center.origin.x + center.size.width / 2.0;
            let y = center.origin.y + center.size.height / 2.0;
            if sideways {
                (y, x)
            } else {
                (x, y)
            }
        };
        let (mould_lane, mould_rank) = center("Mould");
        let (kiln_lane, kiln_rank) = center("Kiln");
        assert!((mould_rank - kiln_rank).abs() < 0.1);
        // The pinned conventional engine reverses this lane order when
        // the nested fixture is rotated, while retaining the shared rank.
        assert_eq!(mould_lane > kiln_lane, sideways);
        let ordinary_gap = center("Sample").1 - mould_rank;
        let longer_gap = center("Sample").1 - center("Gauge").1;
        assert!(ordinary_gap > 0.0);
        assert!(longer_gap > ordinary_gap);
        let outer = bounds("Workshop");
        let inner = bounds("Assembly");
        assert!(contains(outer, inner.origin));
        for label in ["Mould", "Kiln", "Sample", "Gauge"] {
            let classifier = bounds(label);
            assert!(contains(inner, classifier.origin));
            assert!(contains(
                inner,
                classifier.origin.offset(Point {
                    x: classifier.size.width,
                    y: classifier.size.height,
                })
            ));
        }

        let tracks: Vec<_> = graph
            .edges
            .iter()
            .map(|edge| edge.track.unwrap().min_ranks)
            .collect();
        assert_eq!(tracks, [0, 1, 2]);
        let reversed = &graph.edges[2];
        assert_eq!(
            [name(&graph, reversed.from), name(&graph, reversed.to)],
            ["Sample", "Gauge"]
        );
        let route = &placed.edges[&reversed.id].route;
        assert!(contains(bounds("Sample"), route[0]));
        assert!(contains(bounds("Gauge"), *route.last().unwrap()));
    }
}

#[test]
fn disconnected_classifiers_use_scoped_layout_only_links() {
    let input = include_str!("../fixtures/classic-layout/classifier-islands.puml");
    let prepared = prepare(&app(), input, None);
    let graph = compound::<Class>(&prepared);
    let placed = placement(&prepared);
    assert_eq!(graph.edges.len(), 1);
    assert_eq!(placed.edges.len(), 1);
    assert_eq!(graph.placement_links.len(), 5);
    let bounds = |label| {
        let node = graph
            .nodes
            .iter()
             .find(|node| node.labels.iter().any(|band| {
                use diagrs::structural::presentation::LabelContent;
                matches!(&band.content, LabelContent::Text(text, _) if text.lines.iter().any(|line| line.text == label))
            }))
            .unwrap();
        placed.nodes[&node.id].bounds
    };
    let center_x = |label| {
        let node = bounds(label);
        node.origin.x + node.size.width / 2.0
    };
    for row in [["Clover", "Daisy", "Iris"], ["Lotus", "Lilac", "Poppy"]] {
        assert!((center_x(row[0]) - center_x(row[1])).abs() < 0.1);
        assert!((center_x(row[1]) - center_x(row[2])).abs() < 0.1);
        assert!(bounds(row[0]).origin.y > bounds(row[1]).origin.y);
        assert!(bounds(row[1]).origin.y > bounds(row[2]).origin.y);
    }
    assert!(bounds("Clover").origin.x + bounds("Clover").size.width < bounds("Lotus").origin.x);
}

#[test]
fn conventional_ortho_routes_keep_port_anchors_and_label_clearance() {
    let input = include_str!("../fixtures/classic-layout/ortho-routing.puml");
    let prepared = prepare(&app(), input, None);
    let graph = structural(&prepared);
    let placed = placement(&prepared);
    let studio = graph
        .nodes
        .iter()
        .find(|node| name(&graph, node.id) == "Studio")
        .unwrap();
    let frame = placed.nodes[&studio.id].bounds;
    let mut bent = false;
    for edge in &graph.edges {
        let placed_edge = &placed.edges[&edge.id];
        let path = &placed.edge_curves[&edge.id][0];
        let mut start = path.start;
        let mut first_axis = None;
        let label = Rect {
            origin: placed_edge.label.unwrap(),
            size: edge.label.as_ref().unwrap().size,
        };
        let label_right = label.origin.x + label.size.width;
        let label_bottom = label.origin.y + label.size.height;
        let frame_right = frame.origin.x + frame.size.width;
        let frame_bottom = frame.origin.y + frame.size.height;
        let inside = contains(frame, label.origin)
            && contains(
                frame,
                Point {
                    x: label_right,
                    y: label_bottom,
                },
            );
        let outside = label_right < frame.origin.x
            || label_bottom < frame.origin.y
            || label.origin.x > frame_right
            || label.origin.y > frame_bottom;
        assert!(
            inside || outside,
            "relation label crosses the Studio border"
        );
        for segment in &path.segments {
            let points = [segment.control1, segment.control2, segment.end];
            let vertical = points.iter().all(|point| (point.x - start.x).abs() < 0.05);
            let horizontal = points.iter().all(|point| (point.y - start.y).abs() < 0.05);
            assert!(vertical || horizontal);
            if vertical != horizontal {
                let first = first_axis.get_or_insert(vertical);
                bent |= *first != vertical;
            }
            start = segment.end;
        }
        // Graphviz's exterior label box may touch the shaft. Check that the
        // samples never cross the interior of the text box.
        let interior = Rect {
            origin: label.origin.offset(Point { x: 1.0, y: 1.0 }),
            size: diagrs::graphics::Size {
                width: label.size.width - 2.0,
                height: label.size.height - 2.0,
            },
        };
        assert!(!placed_edge
            .route
            .iter()
            .any(|&point| contains(interior, point)));
        for (endpoint, anchor) in [(edge.from, path.start), (edge.to, path.end())] {
            if let Some(port) = placed.ports.get(&endpoint) {
                assert_eq!(anchor, port.anchor);
            }
        }
    }
    assert!(bent);
    let elk = input.replacen("@startuml\n", "@startuml\n!pragma layout elk\n", 1);
    let app = app();
    assert_eq!(prepare(&app, &elk, None).engine, "elk");
    assert_eq!(
        prepare(&app, &elk, Some("graphviz-rust")).engine,
        "graphviz-rust"
    );
}

#[test]
fn conventional_spacing_retains_its_origin_and_yields_to_call_options() {
    let app = app();
    let input = "@startuml\nskinparam nodesep 71\nskinparam NODESEP 45\n\
                 skinparam ranksep 66\nskinparam ranksep 55\nclass A\nclass B\nA --> B\n@enduml";
    let source = SourceFile::new("authored-spacing.puml", input);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let prepare_with_spacing = |layout| {
        app.prepare(
            &blocks[0],
            RenderOptions {
                engine: Some("graphviz-rust"),
                layout,
            },
        )
        .unwrap()
    };
    let authored = prepare_with_spacing(LayoutOptions::default());
    let measured = compound::<Class>(&authored);
    let conventional = measured.conventional_layout.as_ref().unwrap();
    let node = conventional.node_spacing.as_ref().unwrap();
    let rank = conventional.rank_spacing.as_ref().unwrap();
    assert_eq!((node.value, rank.value), (45, 55));
    assert_eq!(
        source.slice(node.origin.location()),
        Some("skinparam NODESEP 45")
    );
    assert_eq!(
        source.slice(rank.origin.location()),
        Some("skinparam ranksep 55")
    );
    let gap = |prepared: &Prepared| {
        let placed = placement(prepared);
        let edge = &measured.edges[0];
        let from = placed.nodes[&edge.from].bounds;
        let to = placed.nodes[&edge.to].bounds;
        to.origin.y - from.origin.y - from.size.height
    };
    assert!((gap(&authored) - 55.0).abs() < 0.1);
    let overridden = prepare_with_spacing(LayoutOptions {
        rank_spacing: Some(23.0),
        node_spacing: None,
    });
    assert!((gap(&overridden) - 23.0).abs() < 0.1);
    for value in ["0", "-4", "+4", "3.5", "bogus", "2147483648"] {
        let input = input.replace("ranksep 55", &format!("ranksep {value}"));
        let measured = compound::<Class>(&prepare(&app, &input, Some("graphviz-rust")));
        assert!(measured.conventional_layout.unwrap().rank_spacing.is_none());
    }
}

#[test]
fn orthogonal_classifier_links_share_the_shortest_parallel_rank() {
    use diagrs::structural::uml::object::Object;

    let app = app();
    for kind in ["class", "object"] {
        let input = format!(
            "@startuml\nskinparam linetype ortho\n{kind} A\n{kind} B\n{kind} C\n\
             A --> B : first\nA --> C : rank\nA -right-> B : side\n@enduml"
        );
        let prepared = prepare(&app, &input, Some("graphviz-rust"));
        let graph = if kind == "class" {
            compound::<Class>(&prepared)
        } else {
            compound::<Object>(&prepared)
        };
        let [first, rank, side] = graph.edges.as_slice() else {
            panic!("expected three authored relations");
        };
        assert_eq!(first.track.unwrap().min_ranks, 1);
        assert_eq!(side.track.unwrap().min_ranks, 0);
        let placed = placement(&prepared);
        let [a, b, c] = [first.from, first.to, rank.to].map(|id| placed.nodes[&id].bounds);
        assert!((a.origin.y - b.origin.y).abs() < 0.1);
        assert!(c.origin.y > a.origin.y + a.size.height);
    }
}

fn assert_orthogonal_branch_order(engine: &str) {
    let input = include_str!("../fixtures/classic-layout/ortho-branch-order.puml");
    let app = app();
    let prepared = prepare(&app, input, Some(engine));
    let graph = structural(&prepared);
    let placed = placement(&prepared);
    let id = |label| {
        graph
            .nodes
            .iter()
            .find(|node| name(&graph, node.id) == label)
            .unwrap()
            .id
    };
    let node = |label| placed.nodes[&id(label)].bounds;
    for row in [
        ["Intake", "Review", "Delivery"],
        ["Triage", "Checklist", "Carrier"],
    ] {
        let [left, middle, right] = row.map(node);
        for (first, next) in [(left, middle), (middle, right)] {
            let gap = next.origin.x - first.origin.x - first.size.width;
            assert!(gap >= 44.5, "{row:?} gap {gap}");
            assert!((first.origin.y - next.origin.y).abs() < 0.1);
        }
    }
    let source = SourceFile::new("branch-spacing.puml", input);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let overridden = app
        .prepare(
            &blocks[0],
            RenderOptions {
                engine: Some(engine),
                layout: LayoutOptions {
                    node_spacing: Some(80.0),
                    rank_spacing: Some(25.0),
                },
            },
        )
        .unwrap();
    let overridden = placement(&overridden);
    let left = overridden.nodes[&id("Intake")].bounds;
    let middle = overridden.nodes[&id("Review")].bounds;
    assert!(middle.origin.x - left.origin.x - left.size.width >= 79.5);
    let top = overridden.nodes[&id("Request")].bounds;
    assert!((left.origin.y - top.origin.y - top.size.height - 25.0).abs() < 0.1);

    for edge in &graph.edges {
        if edge.hidden {
            assert!(prepared
                .scene
                .items
                .iter()
                .all(|item| item.occurrence != Some(edge.id)));
            continue;
        }
        let route = &placed.edges[&edge.id].route;
        assert!(contains(placed.nodes[&edge.from].bounds, route[0]));
        assert!(contains(
            placed.nodes[&edge.to].bounds,
            *route.last().unwrap()
        ));
        assert!(route[0].y < route.last().unwrap().y);
        assert_orthogonal_shaft(cubic_shaft(&prepared, edge.id));
        if let Some(label) = &edge.label {
            let origin = placed.edges[&edge.id].label.unwrap();
            assert!(prepared.scene.items.iter().any(|item| {
                item.occurrence == Some(edge.id)
                    && matches!(&item.paint, Paint::Text { origin: at, text, .. }
                        if *at == origin && text.size == label.size)
            }));
        }
    }
}

#[test]
fn rust_dot_keeps_authored_orthogonal_branches() {
    assert_orthogonal_branch_order("graphviz-rust");
}

#[test]
#[ignore = "requires native Graphviz"]
fn native_dot_keeps_authored_orthogonal_branches() {
    assert_orthogonal_branch_order("graphviz");
}

fn cubic_shaft(prepared: &Prepared, id: Id) -> &[PathCommand] {
    let commands = prepared
        .scene
        .items
        .iter()
        .filter(|item| item.occurrence == Some(id))
        .filter_map(|item| match &item.paint {
            Paint::Path { commands, .. } | Paint::StyledPath { commands, .. } => {
                Some(commands.as_slice())
            }
            _ => None,
        })
        .find(|commands| matches!(commands, [PathCommand::Move(_), PathCommand::Cubic(..), ..]))
        .unwrap();
    // Component painting can append the arrowhead as a separate subpath.
    let length = commands[1..]
        .iter()
        .position(|command| matches!(command, PathCommand::Move(_)))
        .map_or(commands.len(), |index| index + 1);
    &commands[..length]
}

fn assert_orthogonal_shaft(commands: &[PathCommand]) {
    let mut previous = Point::default();
    for &command in commands {
        match command {
            PathCommand::Move(point) => previous = point,
            PathCommand::Cubic(a, b, point) => {
                let same_x = [a, b, point]
                    .iter()
                    .all(|p| (p.x - previous.x).abs() < 0.05);
                let same_y = [a, b, point]
                    .iter()
                    .all(|p| (p.y - previous.y).abs() < 0.05);
                assert!(
                    same_x || same_y,
                    "shaft segment: {previous:?} through {a:?}, {b:?} to {point:?}"
                );
                previous = point;
            }
            _ => panic!("unexpected orthogonal shaft command {command:?}"),
        }
    }
}

#[test]
fn conventional_actor_shafts_clear_caption_and_keep_lateral_side() {
    let fixture = include_str!("../fixtures/classic-layout/actor-caption.puml");
    let ortho = fixture.replacen("@startuml\n", "@startuml\nskinparam linetype ortho\n", 1);
    let app = app();
    for input in [fixture, ortho.as_str()] {
        let prepared = prepare(&app, input, None);
        let graph = compound::<UseCase>(&prepared);
        let placed = placement(&prepared);
        let actor = graph.nodes.iter().find(|node| node.caption_anchor).unwrap();
        let node = &placed.nodes[&actor.id];
        let starts: Vec<_> = graph
            .edges
            .iter()
            .map(|edge| {
                let commands = cubic_shaft(&prepared, edge.id);
                if input == ortho {
                    assert_orthogonal_shaft(commands);
                }
                let PathCommand::Move(start) = commands[0] else {
                    unreachable!()
                };
                start
            })
            .collect();

        let caption_bottom = node.labels[0].y + actor.labels[0].size.height;
        assert!(starts[0].y + 0.1 >= caption_bottom);
        assert!((starts[0].x - (node.bounds.origin.x + node.bounds.size.width / 2.0)).abs() < 0.1);
        assert!((starts[1].x - node.bounds.origin.x).abs() < 0.1);
        assert!(starts[1].y < node.labels[0].y);
    }
}

#[test]
fn conventional_ortho_can_enter_an_actor_from_above() {
    let app = app();
    for endpoint in ["usecase", "component"] {
        let input = format!(
            "@startuml\nskinparam linetype ortho\nactor \"Reader at the gallery\" as Reader\n{endpoint} Portal\nPortal --> Reader\n@enduml"
        );
        let prepared = prepare(&app, &input, None);
        let graph = if endpoint == "usecase" {
            compound::<UseCase>(&prepared)
        } else {
            structural(&prepared)
        };
        let actor = graph.nodes.iter().find(|node| node.caption_anchor).unwrap();
        let node = &placement(&prepared).nodes[&actor.id];
        let shaft = cubic_shaft(&prepared, graph.edges[0].id);
        assert_orthogonal_shaft(shaft);
        let PathCommand::Cubic(_, _, end) = *shaft.last().unwrap() else {
            unreachable!()
        };
        assert!((end.x - (node.bounds.origin.x + node.bounds.size.width / 2.0)).abs() < 0.1);
        assert!((end.y - node.bounds.origin.y).abs() < 0.1);
        let arrow = prepared
            .scene
            .items
            .iter()
            .filter(|item| item.occurrence == Some(graph.edges[0].id))
            .find_map(|item| {
                let commands = match &item.paint {
                    Paint::Path { commands, .. } | Paint::StyledPath { commands, .. } => commands,
                    _ => return None,
                };
                commands.windows(3).find_map(|part| match part {
                    [PathCommand::Move(left), PathCommand::Line(tip), PathCommand::Line(right)]
                        if *tip == end =>
                    {
                        Some([left, right])
                    }
                    _ => None,
                })
            })
            .unwrap();
        assert!(arrow.iter().all(|wing| wing.y < end.y - 5.0));
    }
}

#[test]
fn rust_graphviz_paints_measured_note_callouts() {
    structural_note_callouts("graphviz-rust");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
#[ignore = "requires a host Graphviz 13+ installation and plugins"]
fn native_graphviz_paints_measured_note_callouts() {
    structural_note_callouts("graphviz");
}

#[test]
fn elk_paints_measured_note_callouts() {
    structural_note_callouts("elk");
}

fn structural_note_callouts(engine: &str) {
    use diagrs::{
        graphics::{Color, Item},
        structural::presentation::uml::ClassObject,
    };

    fn paths(items: &[Item], offset: Point) -> Vec<(&Item, Point)> {
        let mut found = Vec::new();
        for item in items {
            match &item.paint {
                Paint::Group {
                    items,
                    offset: local,
                    ..
                } => found.extend(paths(items, offset.offset(*local))),
                Paint::Path { .. } | Paint::StyledPath { .. } => found.push((item, offset)),
                _ => {}
            }
        }
        found
    }

    let app = app();
    let prepared = prepare(
        &app,
        include_str!("../fixtures/annotations/callouts/class.puml"),
        Some(engine),
    );
    let view = prepared.view::<Diagram<ClassObject>>().unwrap();
    let placement = prepared.placement::<PlacedGraph>().unwrap();
    let note_paths = paths(&prepared.scene.items, Point::default());

    let (member_shift, points) = note_paths
        .iter()
        .find_map(|(item, shift)| {
            let Paint::Path {
                commands,
                fill: Some(Color(255, 249, 218)),
                ..
            } = &item.paint
            else {
                return None;
            };
            let id = item.occurrence?;
            matches!(view.object(id), Some(ClassObject::Member(_))).then_some((*shift, commands))
        })
        .expect("member note outline and association");
    let (owner, row, row_height) = compound::<Class>(&prepared)
        .nodes
        .iter()
        .find_map(|node| {
            node.labels
                .iter()
                .position(|label| {
                    matches!(&label.content, LabelContent::Text(text, _) if text.lines[0].text == "dispatch()")
                })
                .map(|index| (node.id, index, node.labels[index].size.height))
        })
        .unwrap();
    let target = &placement.nodes[&owner];
    let [.., PathCommand::Line(base_a), PathCommand::Line(tip), PathCommand::Line(base_b), PathCommand::Close] =
        points.as_slice()
    else {
        panic!("right-side member note needs an integrated wedge");
    };
    assert_eq!(points.len(), 9);
    assert_eq!(tip.x, target.bounds.origin.x + target.bounds.size.width);
    // The operation divider adds six pixels above the visible text band.
    assert_eq!(tip.y, target.labels[row].y + (row_height + 6.0) / 2.0);
    assert!(base_a.x > tip.x);
    assert_eq!(base_a.x, base_b.x);
    assert!(base_a.y > base_b.y);

    let colored = note_paths.iter().find_map(|(item, shift)| {
        let Paint::Path {
            commands,
            fill: Some(Color(255, 228, 225)),
            ..
        } = &item.paint
        else {
            return None;
        };
        let [.., PathCommand::Line(a), PathCommand::Line(tip), PathCommand::Line(b), PathCommand::Close] =
            commands.as_slice()
        else {
            return None;
        };
        assert_eq!(commands.len(), 9);
        assert!(tip.x < a.x && a.x == b.x);
        Some([a.offset(*shift), tip.offset(*shift), b.offset(*shift)])
    }).expect("authored MistyRose wedge");
    let mut dashed = 0;
    let mut relation_notes = 0;
    for (item, _) in &note_paths {
        match &item.paint {
            Paint::Path {
                commands,
                fill: Some(Color(173, 216, 230)),
                ..
            } => {
                assert_eq!(
                    commands.len(),
                    6,
                    "on-link note keeps its independent leader"
                );
                assert!(matches!(
                    view.object(item.occurrence.unwrap()),
                    Some(ClassObject::Relation(_))
                ));
                relation_notes += 1;
            }
            Paint::StyledPath {
                dash: Some(_),
                fill: None,
                ..
            } => dashed += 1,
            _ => {}
        }
    }
    assert_eq!(dashed, 2);
    assert_eq!(relation_notes, 1);
    for command in points {
        if let PathCommand::Move(point) | PathCommand::Line(point) = command {
            let p = point.offset(member_shift);
            assert!((0.0..prepared.scene.size.width).contains(&p.x));
            assert!((0.0..prepared.scene.size.height).contains(&p.y));
        }
    }

    let options = ExportOptions::default();
    let svg = Svg.export(&prepared.scene, &options).unwrap();
    assert!(std::str::from_utf8(&svg.bytes)
        .unwrap()
        .contains("fill=\"#ffe4e1\""));
    let png = Png::default().export(&prepared.scene, &options).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(png.bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let [a, tip, b] = colored;
    // Sample the projected interior just outside the body. A single rounded
    // centroid can land on the antialiased border of a steep pointer.
    let filled = (1..=4).any(|inset| {
        let column = a.x.floor() as usize - inset;
        let fraction = (column as f64 + 0.5 - tip.x) / (a.x - tip.x);
        let y = tip.y + fraction * ((a.y + b.y) / 2.0 - tip.y);
        let center = y.floor() as usize;
        (center - 1..=center + 1).any(|row| {
            let at = row * info.line_size + column * 4;
            pixels[at..at + 4] == [255, 228, 225, 255]
        })
    });
    assert!(filled, "authored fill is missing from the raster pointer");

    let repeated = prepare(
        &app,
        concat!(
            "@startuml\nclass Parcel\n",
            "note right of Parcel #PaleGreen : Weigh\n",
            "note right of Parcel #MistyRose : Seal\n",
            "note right of Parcel #LightBlue : Dispatch\n@enduml\n"
        ),
        Some(engine),
    );
    let repeated_paths = paths(&repeated.scene.items, Point::default());
    let tops = [
        Color(152, 251, 152),
        Color(255, 228, 225),
        Color(173, 216, 230),
    ]
    .map(|color| {
        repeated_paths
            .iter()
            .find_map(|(item, _)| match &item.paint {
                Paint::Path {
                    commands,
                    fill: Some(fill),
                    ..
                } if *fill == color => {
                    let PathCommand::Move(top) = commands[0] else {
                        return None;
                    };
                    assert_eq!(commands.len(), 9);
                    Some(top.y)
                }
                _ => None,
            })
            .expect("repeated note keeps its tapered pointer")
    });
    assert!(tops[0] < tops[1] && tops[1] < tops[2], "{tops:?}");
}

#[test]
fn object_rows_and_diamond_labels_use_measured_geometry() {
    use diagrs::structural::presentation::uml::GraphObject;
    use diagrs::structural::uml::object::{self, Object};

    let app = app();
    let fixture = include_str!("../../plantuml-baseline/cases/class-object-attachments/input.puml");
    let blocks: Vec<_> = fixture.split_inclusive("@enduml").take(5).collect();
    for engine in with_optional_native_graphviz(["graphviz-rust", "elk"]) {
        for block in [blocks[0], blocks[4]] {
            let prepared = prepare(&app, block.trim(), Some(engine));
            let measured = compound::<Object>(&prepared);
            let placed = placement(&prepared);
            let view = prepared
                .view::<Diagram<GraphObject<object::ElementKind, object::RelationKind>>>()
                .unwrap();
            let qualified = if block.contains("réglage") {
                [[true, true], [false, true], [false, false]].as_slice()
            } else {
                [[true, true], [true, true]].as_slice()
            };
            for (edge, expected) in measured.edges.iter().zip(qualified) {
                let route = &placed.edges[&edge.id].route;
                let origin = view.origin(edge.id).unwrap();
                let authored = block.trim().get(origin.authored.bytes()).unwrap();
                let ends = measured
                    .row_anchors
                    .get(&edge.id)
                    .copied()
                    .unwrap_or_default();
                assert_eq!(ends.map(|row| row.is_some()), *expected);
                for (end, (owner, tip)) in
                    [(edge.from, route[0]), (edge.to, *route.last().unwrap())]
                        .into_iter()
                        .enumerate()
                {
                    let Some(anchor) = ends[end] else { continue };
                    let bounds = placed.nodes[&owner].bounds;
                    assert!((tip.y - bounds.origin.y - anchor.offset_y).abs() < 0.02, "{engine} {authored}: wrong row {end}, tip {tip:?} card {bounds:?} measured {anchor:?}");
                    assert!(
                        (tip.x - bounds.origin.x).abs() < 0.02
                            || (tip.x - bounds.origin.x - bounds.size.width).abs() < 0.02
                    );
                    let row = prepared
                        .scene
                        .items
                        .iter()
                        .find(|item| {
                            item.occurrence == Some(anchor.row)
                                && matches!(item.paint, Paint::Text { .. })
                        })
                        .unwrap();
                    let Paint::Text { origin, text, .. } = &row.paint else {
                        unreachable!()
                    };
                    assert!((tip.y - origin.y - text.size.height / 2.0).abs() < 0.02);
                }
                if authored.contains("-l->") {
                    assert!(route[0].x > route.last().unwrap().x, "{engine}: {authored}");
                }
                if authored.contains("<-left-") {
                    assert!(route[0].x < route.last().unwrap().x, "{engine}: {authored}");
                }
                let dashed = prepared.scene.items.iter().any(|item| {
                    item.occurrence == Some(edge.id)
                        && matches!(item.paint, Paint::StyledPath { dash: Some(_), .. })
                });
                assert_eq!(dashed, authored.contains("..>"), "{engine}: {authored}");
            }
        }

        let prepared = prepare(&app, blocks[2].trim(), Some(engine));
        let measured = compound::<Object>(&prepared);
        let placed = placement(&prepared);
        for (index, edge) in measured.edges.iter().enumerate() {
            let route = &placed.edges[&edge.id].route;
            let mut labels = Vec::new();
            let mut marker = None;
            let items = prepared
                .scene
                .items
                .iter()
                .find_map(|item| match &item.paint {
                    Paint::Group { items, .. } if item.occurrence.is_none() => {
                        Some(items.as_slice())
                    }
                    _ => None,
                })
                .unwrap_or(&prepared.scene.items);
            for item in items.iter().filter(|item| item.occurrence == Some(edge.id)) {
                match &item.paint {
                    Paint::Text { origin, text, .. } => labels.push((
                        text.lines[0].text.as_str(),
                        Rect {
                            origin: *origin,
                            size: text.size,
                        },
                    )),
                    Paint::Path {
                        commands,
                        fill: Some(fill),
                        stroke: Some(stroke),
                    } => {
                        if let [PathCommand::Move(tip), PathCommand::Line(a), PathCommand::Line(b), PathCommand::Line(c), PathCommand::Close] =
                            commands.as_slice()
                        {
                            assert_eq!((*tip, fill == stroke), (route[0], index != 1));
                            marker = Some(point_bounds([*tip, *a, *b, *c]));
                        }
                    }
                    _ => {}
                }
            }
            assert_eq!(
                labels.iter().map(|(text, _)| *text).collect::<Vec<_>>(),
                if index == 1 { ["*", "*"] } else { ["1", "*"] },
                "{engine}, edge {index}"
            );
            if engine != "elk" && index == 2 {
                let from = placed.nodes[&edge.from].bounds;
                let to = placed.nodes[&edge.to].bounds;
                assert!(from.origin.x + from.size.width < to.origin.x);
                assert!((route[0].y - route.last().unwrap().y).abs() < 0.02);
            }
            assert!(rect_gap(labels[0].1, labels[1].1) >= 3.0);
            for (end, (_, label)) in labels.into_iter().enumerate() {
                let distance = |p: Point| {
                    (label.origin.x + label.size.width / 2.0 - p.x)
                        .hypot(label.origin.y + label.size.height / 2.0 - p.y)
                };
                let tips = [route[0], *route.last().unwrap()];
                assert!(
                    distance(tips[end]) <= distance(tips[1 - end]),
                    "{engine}: label crossed its opposite end"
                );
                let obstacles = [
                    placed.nodes[&edge.from].bounds,
                    placed.nodes[&edge.to].bounds,
                    marker.unwrap(),
                ];
                assert!(
                    obstacles
                        .into_iter()
                        .chain(route.windows(2).map(|p| point_bounds([p[0], p[1]])))
                        .all(|bounds| rect_gap(label, bounds) >= 3.0),
                    "{engine}: label lost clearance at edge {index}"
                );
            }
        }
        let entity = prepare(&app, blocks[1].trim(), Some(engine));
        let graph = compound::<Class>(&entity);
        let edge = &graph.edges[0];
        let tip = placement(&entity).edges[&edge.id].route.last().unwrap();
        assert!(entity.scene.items.iter().any(|item| {
            item.occurrence == Some(edge.id) && matches!(&item.paint,
                Paint::Path { commands, fill: Some(fill), stroke: Some(stroke) }
                if fill != stroke && matches!(commands.as_slice(),
                    [PathCommand::Move(_), PathCommand::Line(point), PathCommand::Line(_), PathCommand::Close] if point == tip))
        }), "{engine}: missing hollow triangle at the general endpoint");
    }
}

fn point_bounds<const N: usize>(points: [Point; N]) -> Rect {
    let (mut left, mut top) = (points[0].x, points[0].y);
    let (mut right, mut bottom) = (left, top);
    for point in points {
        left = left.min(point.x);
        top = top.min(point.y);
        right = right.max(point.x);
        bottom = bottom.max(point.y);
    }
    Rect {
        origin: Point { x: left, y: top },
        size: diagrs::graphics::Size {
            width: right - left,
            height: bottom - top,
        },
    }
}

fn rect_gap(a: Rect, b: Rect) -> f64 {
    (a.origin.x - b.origin.x - b.size.width)
        .max(b.origin.x - a.origin.x - a.size.width)
        .max(a.origin.y - b.origin.y - b.size.height)
        .max(b.origin.y - a.origin.y - a.size.height)
}

#[test]
fn object_row_routes_keep_outward_stubs_in_transverse_and_unranked_links() {
    use diagrs::structural::uml::object::Object;
    let app = app();
    let cards = "object A {\n first = 0\n second = 1\n}\nobject B {\n first = 0\n second = 1\n}";
    for engine in with_optional_native_graphviz(["graphviz-rust", "elk"]) {
        for (setup, arrow) in [
            ("skinparam linetype ortho", "-right->"),
            ("skinparam linetype ortho", "-->"),
            ("left to right direction", "->"),
            ("", "-[norank]->"),
        ] {
            let input = format!("@startuml\n{setup}\n{cards}\nA::first {arrow} B::second\n@enduml");
            let rendered = prepare(&app, &input, Some(engine));
            let graph = compound::<Object>(&rendered);
            let edge = &graph.edges[0];
            let placed = placement(&rendered);
            let route = &placed.edges[&edge.id].route;
            for (end, owner) in [edge.from, edge.to].into_iter().enumerate() {
                let (tip, adjacent) = if end == 0 {
                    (route[0], route[1])
                } else {
                    let last = route.len() - 1;
                    (route[last], route[last - 1])
                };
                let card = placed.nodes[&owner].bounds;
                let inside = |p: &Point| {
                    p.x > card.origin.x + 0.05
                        && p.x < card.origin.x + card.size.width - 0.05
                        && p.y > card.origin.y + 0.05
                        && p.y < card.origin.y + card.size.height - 0.05
                };
                assert!(
                    route.iter().all(|p| !inside(p)),
                    "{engine} {setup} {arrow} crosses card {end}"
                );
                let anchor = graph.row_anchors[&edge.id][end].unwrap();
                assert!(
                    (tip.y - card.origin.y - anchor.offset_y).abs() < 0.02,
                    "{engine} {setup} {arrow} end {end}"
                );
                let east = (tip.x - card.origin.x - card.size.width).abs() < 0.02;
                assert!(
                    if east {
                        adjacent.x > tip.x
                    } else {
                        adjacent.x < tip.x
                    },
                    "{engine} {setup} {arrow} end {end}: {tip:?} to {adjacent:?} with {card:?}"
                );
            }
            if engine != "elk" && setup.contains("ortho") {
                assert_orthogonal_shaft(cubic_shaft(&rendered, edge.id));
            }
        }
    }
}

#[test]
fn dot_reserves_space_for_wide_cardinalities_on_tall_sibling_cards() {
    use diagrs::structural::uml::object::Object;
    let app = app();
    let fields = (0..15)
        .map(|row| format!("  r{row} = {row}\n"))
        .collect::<String>();
    for ([whole, part], chain) in [
        (["1..*", "2..*"], false),
        (["1 to many", "2 to many"], false),
        (["1..*", "2..*"], true),
    ] {
        let extension = if chain {
            format!("object C {{\n{fields}}}\nB \"{whole}\" o- \"{part}\" C\n")
        } else {
            String::new()
        };
        let input = format!("@startuml\nobject A {{\n{fields}}}\nobject B {{\n{fields}}}\nA \"{whole}\" *- \"{part}\" B\n{extension}@enduml");
        for engine in with_optional_native_graphviz(["graphviz-rust"]) {
            let rendered = prepare(&app, &input, Some(engine));
            let graph = compound::<Object>(&rendered);
            let placed = placement(&rendered);
            assert_eq!(graph.edges.len(), if chain { 2 } else { 1 });
            for edge in &graph.edges {
                let [PathCommand::Move(shaft_start), PathCommand::Cubic(first, second, shaft_end)] =
                    cubic_shaft(&rendered, edge.id)
                else {
                    panic!("{engine}: expected a direct lateral shaft");
                };
                assert!(first.x >= shaft_start.x && second.x >= first.x && shaft_end.x >= second.x);
                let labels = placed.endpoint_labels[&edge.id].map(Option::unwrap);
                let route = &placed.edges[&edge.id].route;
                let cards = [
                    placed.nodes[&edge.from].bounds,
                    placed.nodes[&edge.to].bounds,
                ];
                let marker = rendered.scene.items.iter().find_map(|item| match &item.paint {
                Paint::Path { commands, fill: Some(_), .. } if item.occurrence == Some(edge.id) => {
                    let [PathCommand::Move(tip), PathCommand::Line(a), PathCommand::Line(b), PathCommand::Line(c), PathCommand::Close] = commands.as_slice() else { return None };
                    Some(point_bounds([*tip, *a, *b, *c]))
                }
                _ => None,
            }).unwrap();
                let labels = labels
                    .into_iter()
                    .zip(&graph.endpoint_labels[&edge.id])
                    .map(|(origin, text)| Rect {
                        origin,
                        size: text.as_ref().unwrap().size,
                    })
                    .collect::<Vec<_>>();
                assert!(rect_gap(labels[0], labels[1]) >= 3.0);
                let midpoint =
                    f64::midpoint(cards[0].origin.x + cards[0].size.width, cards[1].origin.x);
                assert!(labels[0].origin.x + labels[0].size.width / 2.0 <= midpoint);
                assert!(labels[1].origin.x + labels[1].size.width / 2.0 >= midpoint);
                for label in labels {
                    assert!(label.origin.x >= 0.0 && label.origin.y >= 0.0);
                    assert!(label.origin.x + label.size.width <= placed.size.width);
                    assert!(label.origin.y + label.size.height <= placed.size.height);
                    assert!(
                        cards
                            .into_iter()
                            .chain([marker])
                            .chain(route.windows(2).map(|p| point_bounds([p[0], p[1]])))
                            .all(|shape| rect_gap(label, shape) >= 3.0),
                        "{engine} {whole} {part}: {label:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn parallel_lateral_diamonds_keep_distinct_routes() {
    use diagrs::structural::uml::object::Object;
    let app = app();
    let input = "@startuml\nobject A\nobject B\nA \"1\" *- \"*\" B\nA \"2\" o- \"0..1\" B\n@enduml";
    for engine in with_optional_native_graphviz(["graphviz-rust"]) {
        let rendered = prepare(&app, input, Some(engine));
        let graph = compound::<Object>(&rendered);
        let placed = placement(&rendered);
        let [first, second] = graph.edges.as_slice() else {
            panic!("two decorated edges")
        };
        assert_ne!(
            placed.edges[&first.id].route, placed.edges[&second.id].route,
            "{engine}"
        );
        assert_ne!(
            placed.edges[&first.id].route[0], placed.edges[&second.id].route[0],
            "{engine}"
        );
    }
}

#[test]
fn component_package_headers_keep_their_roles_in_each_engine() {
    use diagrs::structural::ElementKind;

    let app = app();
    let mut engines = vec!["graphviz-rust", "elk"];
    if std::env::var_os("DIAGRS_TEST_NATIVE_GRAPHVIZ").is_some() {
        engines.push("graphviz");
    }
    for engine in engines {
        for (input, group, leaf, folder, rectangle) in [
            (
                include_str!("../fixtures/annotations/packages/default.puml"),
                "Dispatch hub",
                "Vacant",
                "Job archive",
                false,
            ),
            (
                include_str!("../fixtures/annotations/packages/rectangle.puml"),
                "Supply depot",
                "Queue",
                "Audit cabinet",
                true,
            ),
        ] {
            let prepared = prepare(&app, input, Some(engine));
            let view = prepared.view::<View>().unwrap();
            let measured = structural(&prepared);
            let graph = placement(&prepared);
            let occurrence = |title| {
                measured
                    .nodes
                    .iter()
                    .find(|node| name(&measured, node.id) == title)
                    .unwrap()
            };
            let parent = occurrence(group);
            let child = occurrence(leaf);
            let folder = occurrence(folder);
            assert_eq!(child.parent, Some(parent.id));
            assert_eq!(child.labels.len(), 2, "alias tab and description");
            assert!(view.nodes.iter().any(|node| {
                node.id == folder.id
                    && node.kind == ElementKind::Symbol(diagrs::structural::Symbol::Folder)
            }));
            assert!(graph.nodes[&child.id].bounds.origin.y > graph.nodes[&parent.id].labels[0].y);
            let items = annotation_scene_items(&prepared.scene.items);
            let has_tab = |id| {
                items.iter().any(|item| {
                    item.occurrence == Some(id)
                        && matches!(&item.paint, Paint::Path { commands, .. }
                        | Paint::StyledPath { commands, .. } if commands.len() == 7)
                })
            };
            assert_eq!(has_tab(parent.id), !rectangle, "{engine} {group}");
            assert!(has_tab(child.id), "{engine} {leaf}");
            assert!(has_tab(folder.id), "{engine} folder");
            for edge in &measured.edges {
                let route = &graph.edges[&edge.id].route;
                assert!(!route.is_empty());
            }
            let svg = Svg
                .export(&prepared.scene, &ExportOptions::default())
                .unwrap();
            let svg = roxmltree::Document::parse(str::from_utf8(&svg.bytes).unwrap()).unwrap();
            assert!(svg
                .descendants()
                .any(|item| item.attribute("stroke-dasharray").is_some()));
        }
    }
}

fn annotation_scene_items(items: &[diagrs::graphics::Item]) -> Vec<&diagrs::graphics::Item> {
    let mut result = Vec::new();
    for item in items {
        if let Paint::Group { items, .. } = &item.paint {
            result.extend(annotation_scene_items(items));
        }
        result.push(item);
    }
    result
}

#[test]
fn quoted_member_notes_land_on_the_measured_rows() {
    use diagrs::graphics::Color;
    use diagrs::structural::presentation::uml::ClassObject;

    let app = app();
    let source = include_str!("../fixtures/annotations/packages/member-rows.puml");
    let mut engines = vec!["graphviz-rust", "elk"];
    if std::env::var_os("DIAGRS_TEST_NATIVE_GRAPHVIZ").is_some() {
        engines.push("graphviz");
    }
    for engine in engines {
        let prepared = prepare(&app, source, Some(engine));
        let view = prepared.view::<Diagram<ClassObject>>().unwrap();
        let measured = compound::<Class>(&prepared);
        let placement = placement(&prepared);
        let (&card, lanes) = measured.note_lanes.iter().next().unwrap();
        assert_eq!(lanes.len(), 1);
        assert_eq!(lanes[0].rows.len(), 3);
        if engine != "elk" {
            assert_eq!(placement.notes.len(), 3);
        }
        let bounds = placement.nodes[&card].bounds;
        let notes = annotation_scene_items(&prepared.scene.items);
        for (color, expected, left) in [
            (Color(173, 216, 230), "Pickup window extension", true),
            (Color(255, 192, 203), "Seal number", true),
            (Color(144, 238, 144), "routeCode", true),
            (Color(240, 230, 140), "recalculate", false),
        ] {
            let (id, commands) = notes
                .iter()
                .find_map(|item| {
                    let Paint::Path {
                        fill: Some(fill),
                        commands,
                        ..
                    } = &item.paint
                    else {
                        return None;
                    };
                    (*fill == color && commands.len() == 9)
                        .then_some((item.occurrence.unwrap(), commands))
                })
                .expect("folded note and pointer");
            assert!(matches!(view.object(id), Some(ClassObject::Member(_))));
            let row = notes
                .iter()
                .find_map(|item| match &item.paint {
                    Paint::Text { origin, text, .. } if item.occurrence == Some(id) => {
                        let display = text
                            .lines
                            .iter()
                            .map(|line| line.text.as_str())
                            .collect::<Vec<_>>()
                            .join(" ");
                        display
                            .starts_with(expected)
                            .then_some(origin.y + text.size.height / 2.0)
                    }
                    _ => None,
                })
                .expect("measured text of the targeted row");
            let tip_x = bounds.origin.x + if left { 0.0 } else { bounds.size.width };
            assert!(commands.iter().any(|p| {
                matches!(p, PathCommand::Line(tip) if (tip.x - tip_x).abs() < 1e-5 && (tip.y - row).abs() < 1e-5)
            }), "{engine} {expected}");
        }
        let png = Png::default()
            .export(&prepared.scene, &ExportOptions::default())
            .unwrap();
        assert!(png.bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}

#[test]
fn one_target_named_notes_keep_their_folded_pointer() {
    use diagrs::graphics::Color;

    let app = app();
    for kind in ["class", "object", "component"] {
        let source = include_str!("../fixtures/annotations/packages/named-leaf.puml")
            .replace("component Ticket", &format!("{kind} Ticket"));
        let prepared = prepare(&app, &source, Some("graphviz-rust"));
        let items = annotation_scene_items(&prepared.scene.items);
        assert!(
            items.iter().any(|item| matches!(&item.paint,
                Paint::Path { fill: Some(Color(255, 249, 218)), commands, .. }
                    if commands.len() == 9
            )),
            "{kind}"
        );
    }
}

#[test]
fn class_group_note_leader_reaches_the_painted_package_shelf() {
    use diagrs::structural::presentation::uml::ClassObject;

    let app = app();
    let source = include_str!("../fixtures/annotations/packages/class-group-note.puml");
    for engine in ["graphviz-rust", "elk"] {
        let prepared = prepare(&app, source, Some(engine));
        let view = prepared.view::<Diagram<ClassObject>>().unwrap();
        let items = annotation_scene_items(&prepared.scene.items);
        let mut shelf = None;
        let mut tip = None;
        for item in items {
            let Some(id) = item.occurrence else { continue };
            if !matches!(view.object(id), Some(ClassObject::Package(_))) {
                continue;
            }
            match &item.paint {
                Paint::Path { commands, .. } if commands.len() == 7 => {
                    if let [PathCommand::Move(_), PathCommand::Line(_), PathCommand::Line(point), .., PathCommand::Close] =
                        commands.as_slice()
                    {
                        shelf = Some(point.y);
                    }
                }
                Paint::StyledPath {
                    commands,
                    dash: Some(_),
                    fill: None,
                    ..
                } => {
                    if let Some(PathCommand::Move(point)) = commands.first() {
                        tip = Some(point.y);
                    }
                }
                _ => {}
            }
        }
        let shelf = shelf.expect("package shelf");
        let tip = tip.expect("dashed group leader");
        assert!((shelf - tip).abs() < 1e-5, "{engine}: {shelf} != {tip}");
    }
}
