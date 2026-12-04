#![cfg(feature = "render")]

use diagrs::{
    graphics::{Item, OccurrenceId, Paint, PathCommand, Point, Presenter, Rect},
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
fn explicit_elk_keeps_authored_port_faces_and_horizontal_flow() {
    let (app, presenter) = app_with_elk(false);
    let component_with_port =
        COMPOUND.replace("component \"Receiver\" as Receiver", "portin Receiver");
    let horizontal = COMPOUND.replace("top to bottom direction", "left to right direction");
    for input in [component_with_port, horizontal] {
        let explicit = prepare_with_warnings(&app, &input, None);
        let measured = presenter.measure(explicit.view::<View>().unwrap());
        let placed = explicit.placement::<PlacedGraph>().unwrap();
        assert_eq!(placed.ports.len(), measured.ports.len());
        for port in &measured.ports {
            let anchor = placed.ports[&port.id].anchor;
            let owner = placed.nodes[&port.owner].bounds;
            assert!(on_border(owner, anchor));
            assert!((anchor.x - owner.origin.x).abs() < 0.001);
        }
        for edge in &measured.edges {
            let route = &placed.edges[&edge.id].route;
            for (endpoint, tip) in [(edge.from, route[0]), (edge.to, *route.last().unwrap())] {
                if let Some(port) = placed.ports.get(&endpoint) {
                    assert_eq!(tip, port.anchor);
                } else {
                    assert!(on_border(placed.nodes[&endpoint].bounds, tip));
                }
            }
        }
    }
}

#[test]
fn explicit_elk_preserves_same_side_notes_without_relationships() {
    let (app, presenter) = app_with_elk(false);
    for side in ["left", "right"] {
        let input = format!(
            "@startuml\ncomponent Alpha as A\ncomponent Bravo as B\nnote {side} of A: Alpha note\nnote {side} of B: Bravo note\n@enduml"
        );
        let explicit = prepare(&app, &input, Some("elk"));
        let measured = presenter.measure(explicit.view::<View>().unwrap());
        let placed = explicit.placement::<PlacedGraph>().unwrap();
        assert_eq!(placed.notes.len(), 2);
        for note in &measured.notes {
            let geometry = &placed.notes[&note.annotation];
            let target = placed.nodes[&note.target].bounds;
            assert!(on_border(target, geometry.leader[0]));
            assert!(on_border(geometry.bounds, *geometry.leader.last().unwrap()));
            if side == "left" {
                assert!(geometry.bounds.origin.x + geometry.bounds.size.width < target.origin.x);
            } else {
                assert!(target.origin.x + target.size.width < geometry.bounds.origin.x);
            }
        }
    }
}

#[test]
fn explicit_elk_corrects_a_native_note_that_ranks_above_its_target() {
    let (app, presenter) = app_with_elk(false);
    let source = "@startuml\n!pragma layout elk\ncomponent A\ncomponent B\nA --> B\nnote left of B: EXAMPLE\n@enduml";
    let explicit = prepare(&app, source, None);
    let measured = presenter.measure(explicit.view::<View>().unwrap());
    let placed = explicit.placement::<PlacedGraph>().unwrap();
    let note = &measured.notes[0];
    let geometry = &placed.notes[&note.annotation];
    let target = placed.nodes[&note.target].bounds;
    assert!(geometry.bounds.origin.x + geometry.bounds.size.width < target.origin.x);
    assert!(on_border(target, geometry.leader[0]));
    assert!((geometry.leader[0].x - target.origin.x).abs() < 0.001);
    assert!(on_border(geometry.bounds, *geometry.leader.last().unwrap()));
}

#[test]
fn explicit_elk_uses_authored_rank_spacing_and_hidden_constraints() {
    let (app, presenter) = app_with_elk(false);
    let source = "@startuml\n!pragma layout elk\npackage Outer {\ncomponent A\ninterface B\ncomponent C\nA -[hidden]down-> B\nB --> C : uses\n}\n@enduml";
    let spaced = source.replace("package Outer", "skinparam ranksep 80\npackage Outer");
    let gap = |input| {
        let explicit = prepare(&app, input, None);
        let placed = explicit.placement::<PlacedGraph>().unwrap();
        let measured = presenter.measure(explicit.view::<View>().unwrap());
        let [hidden, visible] = measured.edges.as_slice() else {
            panic!("expected both authored relationships");
        };
        assert!(hidden.hidden);
        assert!(!placed.edges.contains_key(&hidden.id));
        assert!(placed.edges.contains_key(&visible.id));
        let a = placed.nodes[&hidden.from].bounds;
        let b = placed.nodes[&hidden.to].bounds;
        b.origin.y - (a.origin.y + a.size.height)
    };
    assert!(gap(source) > 0.0);
    assert!(gap(&spaced) > gap(source) + 35.0);
}

#[test]
fn explicit_elk_prepares_large_compounds_with_and_without_notes() {
    use std::fmt::Write;

    let (app, presenter) = app_with_elk(false);
    let mut source = String::from("@startuml\n!pragma layout elk\npackage Pipeline {\n");
    for id in 0..24 {
        writeln!(source, "component Stage{id}").unwrap();
    }
    for id in 0..23 {
        writeln!(source, "Stage{id} --> Stage{} : passes result", id + 1).unwrap();
    }
    source.push_str("}\n");
    for suffix in ["@enduml", "note bottom of Stage23: result\n@enduml"] {
        let explicit = prepare(&app, &format!("{source}{suffix}"), None);
        let placed = explicit.placement::<PlacedGraph>().unwrap();
        let measured = presenter.measure(explicit.view::<View>().unwrap());
        assert_eq!(placed.nodes.len(), 25);
        assert_eq!(placed.edges.len(), 23);
        assert_eq!(placed.notes.len(), measured.notes.len());
        for note in &measured.notes {
            let placed_note = &placed.notes[&note.annotation];
            let target = placed.nodes[&note.target].bounds;
            assert!(placed_note.bounds.origin.y > target.origin.y + target.size.height);
            assert!(on_border(target, placed_note.leader[0]));
            assert!(on_border(
                placed_note.bounds,
                *placed_note.leader.last().unwrap()
            ));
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

fn note_leader_tip(items: &[Item], id: OccurrenceId, start: Point) -> Option<Point> {
    items.iter().find_map(|item| match &item.paint {
        Paint::Group { items, .. } => note_leader_tip(items, id, start),
        Paint::Path { commands, .. }
            if item.occurrence == Some(id)
                && commands.first() == Some(&PathCommand::Move(start)) =>
        {
            match commands.last() {
                Some(PathCommand::Line(tip)) => Some(*tip),
                _ => None,
            }
        }
        _ => None,
    })
}

#[test]
fn explicit_elk_reserves_relation_notes_with_and_without_center_text() {
    use diagrs::graphics::NoteTarget;

    let (app, presenter) = app_with_elk(false);
    let source = r#"@startuml
!pragma layout elk
left to right direction
component A
component B
component C
A --> B : Saves request
B --> C
@enduml
"#;
    let noted_source = source
        .replace(
            "A --> B : Saves request",
            "A --> B : Saves request\nnote bottom on link : Queues a copy",
        )
        .replace(
            "B --> C",
            "B --> C\nnote top on link : Watches the retry queue",
        );
    let plain = prepare(&app, source, None);
    let noted = prepare(&app, &noted_source, None);
    let plain = plain.placement::<PlacedGraph>().unwrap();
    let placed = noted.placement::<PlacedGraph>().unwrap();
    let view = noted.view::<View>().unwrap();
    let measured = presenter.measure(view);

    assert_eq!(measured.relation_notes.len(), 2);
    assert!(placed.size.width > plain.size.width);
    for (index, edge) in measured.edges.iter().enumerate() {
        let geometry = &placed.edges[&edge.id];
        assert!(on_border(
            placed.nodes[&edge.from].bounds,
            geometry.route[0]
        ));
        assert!(on_border(
            placed.nodes[&edge.to].bounds,
            *geometry.route.last().unwrap()
        ));
        if let Some(label) = &edge.label {
            let note = &placed.notes[&index];
            let tip = note.leader[0];
            assert!(on_border(note.bounds, *note.leader.last().unwrap()));
            let origin = geometry.label.unwrap();
            assert!((tip.y - (origin.y + label.size.height)).abs() < 0.001);
            assert!(note.bounds.origin.y > tip.y);
        } else {
            // The native center-label box may be below a horizontal shaft.
            // The final note uses the shaft midpoint and remains above the edge
            // even if the reserved box cannot be used there.
            assert!(geometry.label.is_none());
            let anchor = NoteTarget::relationship(edge.id, &geometry.route, None)
                .unwrap()
                .bounds
                .origin;
            let tip = note_leader_tip(&noted.scene.items, edge.id, anchor).unwrap();
            assert!(tip.y < anchor.y);
            assert!(placed.notes[&index].bounds.origin.y > 0.0);
        }
    }
}

#[test]
fn explicit_elk_recovers_from_a_relation_note_leader_crossing() {
    let (app, _) = app_with_elk(false);
    let source = r#"@startuml
!pragma layout elk
left to right direction
component A
component B
component C
component D
component E
component F
B -[#ff0000]-> D
note top on link : Copy operator.\nNext line.
B -[#0000ff]-> A
F -[#0000ff]-> D
F -[#0000ff]-> E
C -[#0000ff]-> D
@enduml
"#;
    let noted = prepare_with_warnings(&app, source, None);
    assert!(noted.warnings.iter().any(|issue| issue
        .message
        .contains("recovered with scene relation notes")));
    let placed = noted.placement::<PlacedGraph>().unwrap();
    let plain_source = source.replace("note top on link : Copy operator.\\nNext line.\n", "");
    let plain = prepare(&app, &plain_source, None);
    let plain = plain.placement::<PlacedGraph>().unwrap();
    assert_eq!(placed.size, plain.size);
    for (id, edge) in &placed.edges {
        assert_eq!(edge.route, plain.edges[id].route);
    }
    let view = noted.view::<View>().unwrap();
    let edge = &view.edges[0];
    let route = &placed.edges[&edge.id].route;
    let anchor = diagrs::graphics::NoteTarget::relationship(edge.id, route, None)
        .unwrap()
        .bounds
        .origin;
    let tip = note_leader_tip(&noted.scene.items, edge.id, anchor).unwrap();
    assert!(tip.y < anchor.y);
}

#[test]
fn explicit_elk_keeps_unranked_relation_notes_in_scene_placement() {
    let (app, _) = app_with_elk(false);
    let source = r#"@startuml
!pragma layout elk
component A
component B
A -[norank]-> B : reads
@enduml
"#;
    let noted_source = source.replace(
        "@enduml",
        "note right on link : Leaves ranking unchanged\n@enduml",
    );
    let plain = prepare(&app, source, None);
    let noted = prepare(&app, &noted_source, None);
    let plain = plain.placement::<PlacedGraph>().unwrap();
    let placed = noted.placement::<PlacedGraph>().unwrap();
    assert_eq!(placed.size, plain.size);
    assert!(placed.notes.is_empty());
    let edge = &noted.view::<View>().unwrap().edges[0];
    let geometry = &placed.edges[&edge.id];
    assert_eq!(geometry.route, plain.edges[&edge.id].route);
    assert_eq!(geometry.label, plain.edges[&edge.id].label);
    assert!(noted.scene.size.width > placed.size.width);
}
