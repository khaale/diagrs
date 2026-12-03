#![cfg(feature = "render")]

use diagrs::{
    graphics::{Paint, PathCommand, Point, Presenter, Rect},
    plantuml,
    structural::presentation::{PlacedGraph, StructuralPresenter, View},
    structural_pipeline, Application, Prepared, RenderOptions, SourceFile,
};

const COMPOUND: &str = include_str!("../fixtures/plantuml-elk/compound.puml");
const LONG_HEADING: &str = include_str!("../fixtures/plantuml-elk/long-heading.puml");

fn app_with_elk(replace_builtin: bool) -> (Application, StructuralPresenter) {
    let font =
        diagrs::graphics::Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice())
            .unwrap();
    let mut pipeline = structural_pipeline(font.clone());
    pipeline.set_default_engine("elk");
    if replace_builtin {
        pipeline.register_engine("ELK", diagrs::elk::Elk::default());
    }
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    app.register_pipeline(pipeline).unwrap();
    (app, StructuralPresenter::new(font))
}

fn prepare(app: &Application, input: &str, engine: Option<&str>) -> Prepared {
    let result = prepare_with_warnings(app, input, engine);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    result
}

fn prepare_with_warnings(app: &Application, input: &str, engine: Option<&str>) -> Prepared {
    let source = SourceFile::new("compound.puml", input);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let result = app
        .prepare(
            &blocks[0],
            RenderOptions {
                engine,
                ..RenderOptions::default()
            },
        )
        .unwrap();
    assert_eq!(result.engine, "elk");
    result
}

fn contains(outer: Rect, inner: Rect) -> bool {
    let epsilon = 0.001;
    inner.origin.x >= outer.origin.x - epsilon
        && inner.origin.y >= outer.origin.y - epsilon
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width + epsilon
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height + epsilon
}

fn on_border(bounds: Rect, point: Point) -> bool {
    let x = point.x - bounds.origin.x;
    let y = point.y - bounds.origin.y;
    let epsilon = 0.001;
    (-epsilon..=bounds.size.width + epsilon).contains(&x)
        && (-epsilon..=bounds.size.height + epsilon).contains(&y)
        && [x, y, x - bounds.size.width, y - bounds.size.height]
            .iter()
            .any(|distance| distance.abs() < epsilon)
}

#[test]
fn explicit_elk_keeps_compounds_readable_and_attached() {
    let (app, presenter) = app_with_elk(false);
    for input in [COMPOUND, LONG_HEADING] {
        let authored = prepare(&app, input, None);
        let source = input.replace("!pragma layout elk\n", "");
        let explicit = prepare(&app, &source, Some("ELK"));
        let default = prepare(&app, &source, None);

        let placed = authored.placement::<PlacedGraph>().unwrap();
        let other = explicit.placement::<PlacedGraph>().unwrap();
        let original = default.placement::<PlacedGraph>().unwrap();
        assert_eq!(placed.size, other.size);
        assert!(
            placed.size.height < original.size.height,
            "expected a shorter layout, got {:?} from {:?} for {input}",
            placed.size,
            original.size
        );

        let view = authored.view::<View>().unwrap();
        let measured = presenter.measure(view);
        let viewport = Rect {
            origin: Point::default(),
            size: placed.size,
        };

        for node in &measured.nodes {
            let frame = &placed.nodes[&node.id];
            let outer = node
                .parent
                .map_or(viewport, |parent| placed.nodes[&parent].bounds);
            assert!(contains(outer, frame.bounds));
            for (&origin, label) in frame.labels.iter().zip(&node.labels) {
                let mut text_area = frame.bounds;
                text_area.origin.x += node.label_left_inset;
                text_area.size.width -= node.label_left_inset + node.label_right_inset();
                assert!(contains(
                    text_area,
                    Rect {
                        origin,
                        size: label.size
                    }
                ));
            }
        }
        for edge in &measured.edges {
            let geometry = &placed.edges[&edge.id];
            assert_eq!(geometry.route, other.edges[&edge.id].route);
            assert!(on_border(
                placed.nodes[&edge.from].bounds,
                geometry.route[0]
            ));
            assert!(on_border(
                placed.nodes[&edge.to].bounds,
                *geometry.route.last().unwrap()
            ));
            assert!(contains(
                viewport,
                Rect {
                    origin: geometry.label.unwrap(),
                    size: edge.label.as_ref().unwrap().size,
                }
            ));
        }
    }
}

#[test]
fn explicit_elk_keeps_the_existing_profile_for_authored_ports_and_horizontal_flow() {
    let (app, presenter) = app_with_elk(false);
    let component_with_port =
        COMPOUND.replace("component \"Receiver\" as Receiver", "portin Receiver");
    let horizontal = COMPOUND.replace("top to bottom direction", "left to right direction");
    for (input, ports) in [(component_with_port, 1), (horizontal, 0)] {
        let explicit = prepare(&app, &input, None);
        let source = input.replace("!pragma layout elk\n", "");
        let regular = prepare(&app, &source, None);
        let measured = presenter.measure(explicit.view::<View>().unwrap());
        let placed = explicit.placement::<PlacedGraph>().unwrap();
        let original = regular.placement::<PlacedGraph>().unwrap();
        assert_eq!(placed.size, original.size);
        assert_eq!(placed.ports.len(), ports);
        for port in &measured.ports {
            let anchor = placed.ports[&port.id].anchor;
            let owner = placed.nodes[&port.owner].bounds;
            assert!((anchor.x - owner.origin.x).abs() < 0.001);
            assert_eq!(anchor, original.ports[&port.id].anchor);
        }
        for edge in &measured.edges {
            assert_eq!(placed.edges[&edge.id].route, original.edges[&edge.id].route);
        }
    }
}

#[test]
fn explicit_elk_preserves_same_side_notes_without_relationships() {
    let (app, _) = app_with_elk(false);
    for side in ["left", "right"] {
        let input = format!(
            "@startuml\ncomponent Alpha as A\ncomponent Bravo as B\nnote {side} of A: Alpha note\nnote {side} of B: Bravo note\n@enduml"
        );
        let explicit = prepare(&app, &input, Some("elk"));
        let generic = prepare(&app, &input, None);
        let explicit = explicit.placement::<PlacedGraph>().unwrap();
        let generic = generic.placement::<PlacedGraph>().unwrap();
        assert_eq!(explicit.size, generic.size);
        assert_eq!(explicit.notes.len(), 2);
        for (id, note) in &explicit.notes {
            assert_eq!(note.bounds, generic.notes[id].bounds);
            assert_eq!(note.leader, generic.notes[id].leader);
        }
    }
}

#[test]
fn registering_elk_replaces_the_builtin_profile_for_explicit_requests() {
    let (builtin, _) = app_with_elk(false);
    let (replacement, _) = app_with_elk(true);
    let source = COMPOUND.replace("!pragma layout elk\n", "");
    let prior = prepare(&builtin, &source, None);
    let replaced = prepare(&replacement, COMPOUND, Some("eLK"));
    let prior = prior.placement::<PlacedGraph>().unwrap();
    let replaced = replaced.placement::<PlacedGraph>().unwrap();
    assert_eq!(prior.size, replaced.size);
    for (id, edge) in &prior.edges {
        assert_eq!(edge.route, replaced.edges[id].route);
    }
}

#[test]
fn explicit_elk_ranks_by_plantuml_order_and_paints_semantic_arrowheads() {
    let (app, _) = app_with_elk(false);
    let source = include_str!("../fixtures/plantuml-elk/ranking.puml");
    let result = prepare_with_warnings(&app, source, None);
    let view = result.view::<View>().unwrap();
    let placed = result.placement::<PlacedGraph>().unwrap();
    let [alpha, bravo, charlie, delta, echo, foxtrot] = view
        .nodes
        .iter()
        .map(|node| node.id)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    // Java puts Bravo, Alpha/Delta, Charlie, Echo and Foxtrot on successive layers.
    let y = |id| placed.nodes[&id].bounds.origin.y;
    assert!((y(alpha) - y(delta)).abs() < 0.001);
    for [above, below] in [
        [bravo, alpha],
        [alpha, charlie],
        [charlie, echo],
        [echo, foxtrot],
    ] {
        assert!(y(above) < y(below));
    }
    let semantic_pairs = [
        [alpha, bravo],
        [charlie, alpha],
        [charlie, delta],
        [charlie, echo],
        [echo, foxtrot],
    ];
    for (edge, [from, to]) in view.edges.iter().zip(semantic_pairs) {
        assert_eq!([edge.from, edge.to], [from, to]);
        let route = &placed.edges[&edge.id].route;
        let tip = *route.last().unwrap();
        assert!(on_border(placed.nodes[&from].bounds, route[0]));
        assert!(on_border(placed.nodes[&to].bounds, tip));
        let path = result
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Path { commands, .. } if item.occurrence == Some(edge.id) => Some(commands),
                _ => None,
            })
            .unwrap();
        assert!(matches!(&path[route.len()..], [
            PathCommand::Move(_), PathCommand::Line(head), PathCommand::Line(_)
        ] if *head == tip));
    }

    let horizontal = source.replace(
        "!pragma layout elk",
        "!pragma layout elk\nleft to right direction",
    );
    let result = prepare_with_warnings(&app, &horizontal, None);
    let placed = result.placement::<PlacedGraph>().unwrap();
    let x = |id| placed.nodes[&id].bounds.origin.x;
    assert!(x(bravo) < x(alpha) && x(alpha) < x(charlie));
}

#[test]
fn explicit_elk_measures_the_lines_it_paints() {
    let (app, _) = app_with_elk(false);
    let source = include_str!("../fixtures/plantuml-elk/label-width.puml");
    let default = source.replace("skinparam maxMessageSize 60\n", "");
    let lines = |input: &str| {
        let rendered = prepare(&app, input, None);
        let edge = &rendered.view::<View>().unwrap().edges[0];
        let (origin, text) = rendered
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. } if item.occurrence == Some(edge.id) => {
                    Some((*origin, text))
                }
                _ => None,
            })
            .unwrap();
        let placed = rendered.placement::<PlacedGraph>().unwrap();
        assert_eq!(placed.edges[&edge.id].label, Some(origin));
        assert!(contains(
            Rect {
                origin: Point::default(),
                size: placed.size
            },
            Rect {
                origin,
                size: text.size
            }
        ));
        text.lines
            .iter()
            .map(|line| line.text.trim().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(&default), ["alpha beta gamma delta", "manual break"]);
    let wrapped = ["alpha", "beta", "gamma", "delta", "manual", "break"];
    assert_eq!(lines(source), wrapped);
    assert_eq!(lines(&source.replace("60", "-60")), wrapped);
    assert_eq!(
        lines(&source.replace(
            "maxMessageSize 60",
            "wrapMessageWidth 60\nskinparam maxMessageSize 1000"
        )),
        wrapped
    );
    assert_eq!(lines(&source.replace("60", "0")), lines(&default));
}
