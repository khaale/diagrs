#![cfg(feature = "uml-render")]

use diagrs::{
    graphics::{Font, OccurrenceId, Paint, PathCommand, Presenter},
    plantuml,
    state::{Endpoint, StateId, StateObject},
    structural::{
        presentation::{
            uml::{Diagram, GraphObject},
            PlacedGraph,
        },
        uml::use_case::{self, UseCase},
    },
    svg::Svg,
    timing::{
        presentation::{TimingObject, TimingPresenter, View as TimingView},
        LifelineId, Timing,
    },
    Application, Block, Rendered, SourceFile,
};

fn font() -> Font {
    Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap()
}

fn render(body: &str) -> (Block, Rendered) {
    let source = SourceFile::new("uml.puml", format!("@startuml\n{body}\n@enduml"));
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    app.register_uml_renderers(&font()).unwrap();
    let mut blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let block = blocks.pop().unwrap();
    block.validate_strict().unwrap();
    let rendered = app.render(&block, None, &Svg).unwrap();
    (block, rendered)
}

#[test]
fn use_case_dependencies_and_object_fields_measure_rich_labels() {
    for (body, expected) in [
        ("usecase Pay\nusecase Verify\nPay ..> Verify : <<include>> <color:#a02030>validate</color>", "«include»"),
        ("object Order {\ndisplay = <color:#a02030>validate</color>\n}", "display = "),
    ] {
        let (_, rendered) = render(body);
        let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
        let xml = roxmltree::Document::parse(svg).unwrap();
        let titles: Vec<_> = xml.descendants().filter(|node| node.has_tag_name("title"))
            .filter_map(|node| node.text()).collect();
        assert!(titles.iter().any(|title| title.trim() == expected.trim()), "{titles:?}");
        assert!(titles.contains(&"validate"));
        assert!(svg.contains("#a02030"));
    }
}

#[test]
fn navigable_actor_association_has_a_source_linked_arrowhead() {
    for (arrow, kind, expected_paths) in [
        ("--", use_case::RelationKind::Association, 1),
        ("-->", use_case::RelationKind::DirectedAssociation, 2),
    ] {
        let (block, rendered) = render(&format!("actor A\nusecase B\nA {arrow} B"));
        let relation = &block.model::<UseCase>().unwrap().graph().relations()[0];
        assert_eq!(relation.kind, kind);
        type View = Diagram<GraphObject<use_case::ElementKind, use_case::RelationKind>>;
        let view = rendered.view::<View>().unwrap();
        let id = GraphObject::Relation(relation.id);
        let paths = rendered
            .scene
            .items
            .iter()
            .filter(|item| matches!(item.paint, Paint::Path { .. }))
            .filter_map(|item| item.occurrence)
            .filter(|&occurrence| view.object(occurrence) == Some(&id));
        assert_eq!(
            paths
                .inspect(|&occurrence| {
                    assert_eq!(view.origin(occurrence), Some(&relation.origin));
                })
                .count(),
            expected_paths
        );
    }
}

#[test]
fn state_arrows_meet_the_rounded_outline() {
    let (_, rendered) = render("skinparam RoundCorner 50\nstate D\nX0 --> D\nX1 --> D\nX2 --> D");
    let view = rendered.view::<Diagram<StateObject>>().unwrap();
    let placement = rendered.placement::<PlacedGraph>().unwrap();
    let destination = placement
        .nodes
        .iter()
        .find_map(|(&id, node)| {
            (view.object(id) == Some(&StateObject::Endpoint(Endpoint::State(StateId(0)))))
                .then_some(node.bounds)
        })
        .unwrap();
    let radius = (destination.size.height / 2.0)
        .min(destination.size.width / 2.0)
        .min(25.0);
    let bounds = destination;
    let mut tips = Vec::new();
    for item in &rendered.scene.items {
        let Some(id) = item.occurrence else { continue };
        if !matches!(view.object(id), Some(StateObject::Transition(_))) {
            continue;
        }
        let Paint::Path { commands, .. } = &item.paint else {
            continue;
        };
        if let [PathCommand::Move(_), PathCommand::Line(tip), PathCommand::Line(_)] =
            commands.as_slice()
        {
            tips.push(*tip);
        }
    }
    assert_eq!(tips.len(), 3);
    assert!(
        tips.iter()
            .filter(|tip| {
                tip.x < bounds.origin.x + radius
                    || tip.x > bounds.origin.x + bounds.size.width - radius
            })
            .all(|tip| tip.y > bounds.origin.y + 0.1),
        "{tips:?}"
    );
}

#[test]
fn timing_places_large_ticks_and_dense_styled_messages_inside_the_scene() {
    let mut body =
        String::from("skinparam ArrowColor #ff0000\nrobust \"A\" as A\nconcise \"B\" as B\n");
    body.push_str("@9007199254740991\nA is X\nB is Y\n");
    for index in 1..=12 {
        body.push_str(&format!("A -> B : message {index}\n"));
    }
    let (block, rendered) = render(&body);
    let view = rendered.view::<TimingView>().unwrap();
    let model = block.model::<Timing>().unwrap();
    let last_event = model.events.len() - 1;
    let message = OccurrenceId(model.lifelines.len() + last_event);
    let timestamp = OccurrenceId(model.lifelines.len() + model.events.len());
    assert_eq!(
        view.object(OccurrenceId(0)),
        Some(TimingObject::Lifeline(LifelineId(0)))
    );
    assert_eq!(view.object(message), Some(TimingObject::Event(last_event)));
    assert_eq!(view.origin(message), Some(&model.events[last_event].origin));
    assert_eq!(
        view.object(timestamp),
        Some(TimingObject::Timestamp(model.events[0].time))
    );
    assert_eq!(view.origin(timestamp), Some(&model.events[0].time_origin));
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    assert!(svg.contains("#ff0000"));
    assert!(svg.contains("message 12"));
    for item in &rendered.scene.items {
        if let Paint::Text { origin, text, .. } = &item.paint {
            assert!(origin.x >= 0.0 && origin.y >= 0.0);
            assert!(origin.x + text.size.width <= rendered.scene.size.width);
            assert!(origin.y + text.size.height <= rendered.scene.size.height);
        }
    }
}

#[test]
fn timing_remeasures_labels_at_engine_selected_widths() {
    let (block, _) = render("robust \"A lifeline name with words\" as A\n@0\nA is X");
    let model = block.model::<diagrs::timing::Timing>().unwrap();
    let presenter = TimingPresenter::new(font());
    let view = presenter.view(model);
    let measured = presenter.measure(&view);
    let constrained = presenter.measure_with_widths(&view, &[(OccurrenceId(0), 32.0)].into());
    assert!(constrained.lanes[0].title.size.height > measured.lanes[0].title.size.height);
}
