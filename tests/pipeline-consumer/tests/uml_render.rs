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
    render_source(&source)
}

fn render_source(source: &SourceFile) -> (Block, Rendered) {
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    app.register_uml_renderers(&font()).unwrap();
    let mut blocks = app.analyze(plantuml::NOTATION, source).unwrap();
    let block = blocks.pop().unwrap();
    block.validate_strict().unwrap();
    let rendered = app.render(&block, None, &Svg).unwrap();
    (block, rendered)
}

#[test]
fn class_members_measure_source_linked_rich_rows_at_the_authored_width() {
    use diagrs::{
        graphics::{FragmentPaint, MeasuredText},
        rich_text::{Inline, RichBlock},
        structural::{
            presentation::uml::ClassObject,
            uml::class::{Class, Member, MemberKind, Visibility},
        },
        UmlPresentation,
    };

    let fixture = include_str!("../fixtures/compatibility/composition/class-member-rich-text.puml");
    let body = fixture.strip_prefix("@startuml\n").unwrap().trim_end();
    let body = body.strip_suffix("\n@enduml").unwrap();
    let source = SourceFile::new("uml.puml", format!("@startuml\n{body}\n@enduml"));
    let (block, natural) = render_source(&source);
    let model = block.model::<Class>().unwrap();
    let presentation = block.presentation::<UmlPresentation>().unwrap();
    let member = |name| model.members().iter().find(|row| row.name == name).unwrap();
    let view = natural.view::<Diagram<ClassObject>>().unwrap();
    let row_text = |row: &Member| {
        natural
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { text, .. }
                    if item.occurrence.and_then(|id| view.object(id))
                        == Some(&ClassObject::Member(row.id)) =>
                {
                    Some(text)
                }
                _ => None,
            })
            .unwrap()
    };
    let rich = |name| presentation.member_label(member(name).id.index()).unwrap();

    let mass = member("mass");
    assert_eq!(mass.kind, MemberKind::Attribute);
    assert_eq!(mass.visibility, Some(Visibility::Public));
    assert_eq!(mass.type_name.as_deref(), Some("Decimal <i>Observed"));
    let field = member("café");
    assert!(field.details.required);
    assert_eq!(
        source.slice(&field.origin.authored),
        Some("*café : Decimal <i>Relevé")
    );
    let operation = member("read");
    assert_eq!(operation.kind, MemberKind::Operation);
    assert!(operation.details.is_static);
    assert_eq!(operation.parameters[0].name, "input");
    assert_eq!(operation.parameters[0].type_name, "Decimal");
    let checkpoint = "checkpoint : Text <i>First\\nNext</i>end";
    assert_eq!(member(checkpoint).kind, MemberKind::TextRow);

    for (name, authored, value) in [
        ("mass", "<i>Observed", "Observed"),
        ("café", "<i>Relevé", "Relevé"),
        ("read", "<i>Result", "Result"),
        ("state", "<i>Derived</i>", "Derived"),
        (checkpoint, "<i>First", "First"),
    ] {
        let RichBlock::Paragraph(content) = &rich(name).blocks[0].value else {
            panic!("expected member paragraph")
        };
        let (node, inner) = content
            .iter()
            .find_map(|node| match &node.value {
                Inline::Styled { style, content } if style.italic == Some(true) => {
                    Some((node, content))
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(
            source.slice(node.origins[0].source.as_ref().unwrap()),
            Some(authored)
        );
        assert_eq!(
            source.slice(inner[0].origins[0].source.as_ref().unwrap()),
            Some(value)
        );
        let text = row_text(member(name));
        assert!(text.rich.iter().any(|fragment| {
            matches!(&fragment.paint, FragmentPaint::Text(run) if run.text == value)
                && fragment.bounds.origin.x + fragment.bounds.size.width <= text.size.width + 0.001
        }));
    }

    assert_eq!(
        rich("state").plain_text(),
        "state : Text Derived from the reading"
    );
    assert_eq!(rich("escaped").plain_text(), "escaped : Text <i>example");
    assert_eq!(rich("code").plain_text(), "code : Text <i>literal");
    assert_eq!(
        rich(checkpoint).plain_text(),
        "checkpoint : Text First\nNext</i>end"
    );
    assert_eq!(rich("html").plain_text(), "html : Text one<br>line");
    assert_eq!(
        rich("literalBreak").plain_text(),
        r"literalBreak : Text one\nline"
    );
    assert_eq!(
        rich("escapedThenBreak").plain_text(),
        "escapedThenBreak : Text one\\\nline"
    );
    let RichBlock::Paragraph(empty_pair) = &rich("empty").blocks[0].value else {
        panic!("expected member paragraph")
    };
    assert!(
        matches!(&empty_pair[1].value, Inline::Styled { style, content }
        if style.italic == Some(true)
        && matches!(&content[0].value, Inline::Text(text) if text == "</i>end"))
    );
    let visible = |text: &MeasuredText| {
        if text.rich.is_empty() {
            return text
                .lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<String>();
        }
        text.rich
            .iter()
            .filter_map(|fragment| match &fragment.paint {
                FragmentPaint::Text(run) => Some(run.text.as_str()),
                _ => None,
            })
            .collect()
    };
    for (name, value) in [
        ("shape", "shape : Map<i>"),
        (
            "Terminal style of untyped prose <i>",
            "Terminal style of untyped prose <i>",
        ),
        ("unknown", "unknown : Text <quartz>untouched"),
        ("next", "next : Decimal"),
        ("******", "**"),
        ("***", "***"),
    ] {
        assert_eq!(visible(row_text(member(name))), value);
    }
    let wide_rows = ["explanation", "description"];
    for name in wide_rows {
        let text = row_text(member(name));
        assert_eq!(text.lines.len(), 1);
        assert!(text.size.width > 360.0);
    }
    assert_eq!(
        rich("break").plain_text(),
        "break : first line\nsecond line"
    );
    let (_, constrained) = render(&format!(
        "skinparam classAttributeIconSize 0\n<style>\nclass {{\nMaximumWidth 180\n}}\n</style>\n{body}"
    ));
    let constrained_view = constrained.view::<Diagram<ClassObject>>().unwrap();
    for name in wide_rows {
        let member = member(name);
        let text = constrained
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { text, .. }
                    if item.occurrence.and_then(|id| constrained_view.object(id))
                        == Some(&ClassObject::Member(member.id)) =>
                {
                    Some(text)
                }
                _ => None,
            })
            .unwrap();
        assert!(text.lines.len() > 1);
        assert!(text.size.width <= 180.0);
    }
    assert!(constrained.scene.size.height > natural.scene.size.height);
    let svg = std::str::from_utf8(&constrained.artifact.bytes).unwrap();
    assert!(svg.contains("<title>+</title>"));
}

#[test]
fn entity_compartments_and_class_legend_use_measured_text_columns() {
    use diagrs::{
        graphics::FragmentPaint,
        structural::{
            presentation::uml::ClassObject,
            uml::class::{Class, MemberKind},
        },
    };
    let fixture = include_str!("../fixtures/compatibility/composition/class.puml");
    let body = fixture
        .strip_prefix("@startuml\n")
        .unwrap()
        .strip_suffix("@enduml\n")
        .unwrap();
    let (block, natural) = render(body);
    let model = block.model::<Class>().unwrap();
    let view = natural.view::<Diagram<ClassObject>>().unwrap();
    let mut columns = vec![Vec::new()];
    for member in model.members() {
        if member.kind == MemberKind::Separator {
            columns.push(Vec::new());
            continue;
        }
        let origin = natural
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { origin, .. }
                    if item.occurrence.and_then(|id| view.object(id))
                        == Some(&ClassObject::Member(member.id)) =>
                {
                    Some(*origin)
                }
                _ => None,
            })
            .unwrap();
        columns.last_mut().unwrap().push(origin.x);
    }
    assert_eq!(columns.iter().map(Vec::len).collect::<Vec<_>>(), [4, 2]);
    assert!(columns
        .iter()
        .all(|xs| xs.windows(2).all(|pair| pair[0] == pair[1])));
    assert!(columns[0][0] > columns[1][0]);

    let (_, wrapped) = render(&format!(
        "<style>\nlegend {{\nMaximumWidth 180\n}}\n</style>\n{body}"
    ));
    assert!(natural.scene.size.width > 360.0);
    assert!(wrapped.scene.size.width < natural.scene.size.width);
    assert!(wrapped.scene.size.height > natural.scene.size.height);
    fn legend_text(items: &[diagrs::graphics::Item]) -> Option<&diagrs::graphics::MeasuredText> {
        items.iter().find_map(|item| match &item.paint {
            Paint::Group { items, .. } => legend_text(items),
            Paint::Text { text, .. }
                if text
                    .lines
                    .iter()
                    .any(|line| line.text.contains("Inventory records")) =>
            {
                Some(text)
            }
            _ => None,
        })
    }
    let legend = legend_text(&natural.scene.items).unwrap();
    let bounds = |word| {
        legend
            .rich
            .iter()
            .find_map(|part| match &part.paint {
                FragmentPaint::Text(line) if line.text == word => Some(part.bounds),
                _ => None,
            })
            .unwrap()
    };
    let current = bounds("Current").origin;
    let previous = bounds("Previous").origin;
    assert_eq!(current.x, previous.x);
    assert!(current.y < previous.y);
    let right = |rect: diagrs::graphics::Rect| rect.origin.x + rect.size.width;
    assert!(
        (right(bounds("Pending"))
            - right(bounds(
                "Recorded counts and their monthly reconciliation status"
            )))
        .abs()
            < 1e-9
    );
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
fn both_state_alias_orders_render_the_display_names() {
    let source = SourceFile::new(
        "state-alias-orders.puml",
        include_str!("../../plantuml-baseline/cases/state-alias-orders/input.puml"),
    );
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../plantuml-baseline/cases/state-alias-orders/expected.json"
    ))
    .unwrap();
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    app.register_uml_renderers(&font()).unwrap();
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 2);
    for (index, block) in blocks.iter().enumerate() {
        block.validate_strict().unwrap();
        let rendered = app.render(block, None, &Svg).unwrap();
        let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
        let xml = roxmltree::Document::parse(svg).unwrap();
        let titles: Vec<_> = xml
            .descendants()
            .filter(|node| node.has_tag_name("title"))
            .filter_map(|node| node.text())
            .collect();
        for label in expected["blocks"][index]["facts"]["view"]["labels"]
            .as_array()
            .unwrap()
        {
            assert!(titles.contains(&label.as_str().unwrap()), "{titles:?}");
        }
        for alias in ["is", "Tray", "Shoot"] {
            assert!(!titles.contains(&alias), "{titles:?}");
        }
    }
}

#[test]
fn residual_state_commands_render_rows_and_apply_elk_constraints() {
    use std::collections::BTreeMap;

    let source = SourceFile::new(
        "state-residual.puml",
        include_str!("../../plantuml-baseline/cases/state-residual/input.puml"),
    );
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    app.register_uml_renderers(&font()).unwrap();
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../plantuml-baseline/cases/state-residual/expected.json"
    ))
    .unwrap();
    let presenter = diagrs::structural::presentation::uml::CompoundPresenter::<
        diagrs::state::StateMachine,
    >::new(font());
    let model = blocks[2].model::<diagrs::state::StateMachine>().unwrap();
    let measured = presenter.measure(&presenter.view(model));
    assert_eq!(
        measured.edges[0].direction.as_ref().unwrap().value,
        diagrs_core::Direction::Left
    );

    for index in [0, 1, 2, 3, 4, 5, 8, 9, 11, 12] {
        let block = &blocks[index];
        block.validate_strict().unwrap();
        let rendered = app.render(block, None, &Svg).unwrap();
        let view = rendered.view::<Diagram<StateObject>>().unwrap();
        let mut positions = BTreeMap::new();
        let mut dividers = std::collections::HashMap::new();
        let mut arrows = 0;
        for item in &rendered.scene.items {
            let Some(id) = item.occurrence else { continue };
            match &item.paint {
                Paint::Text { origin, text, .. } => {
                    let label = &text.lines[0].text;
                    positions.insert(label.as_str(), *origin);
                    if index == 0 && label.contains(':') {
                        let authored = format!("S : {label}");
                        assert_eq!(
                            source.slice(&view.origin(id).unwrap().authored),
                            Some(authored.as_str())
                        );
                    }
                }
                Paint::Path { commands, .. } => {
                    if let (
                        [PathCommand::Move(left), PathCommand::Line(right)],
                        Some(StateObject::Endpoint(Endpoint::State(state))),
                    ) = (commands.as_slice(), view.object(id))
                    {
                        if left.y == right.y && left.x != right.x {
                            *dividers.entry(*state).or_insert(0) += 1;
                        }
                    }
                    if matches!(view.object(id), Some(StateObject::Transition(_)))
                        && matches!(
                            commands.as_slice(),
                            [
                                PathCommand::Move(_),
                                PathCommand::Line(_),
                                PathCommand::Line(_)
                            ]
                        )
                    {
                        arrows += 1;
                    }
                }
                _ => {}
            }
        }
        let expected = &expected["blocks"][index]["facts"]["view"];
        let labels: Vec<_> = expected["labels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|label| label.as_str().unwrap())
            .collect();
        let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
        let xml = roxmltree::Document::parse(svg).unwrap();
        let titles: std::collections::BTreeSet<_> = xml
            .descendants()
            .filter(|node| node.has_tag_name("title"))
            .filter_map(|node| node.text())
            .collect();
        assert_eq!(
            titles,
            labels.iter().copied().collect(),
            "fixture block {}",
            index + 1
        );
        if index == 0 {
            assert!(labels
                .windows(2)
                .all(|pair| positions[pair[0]].y < positions[pair[1]].y));
            assert_eq!(dividers.get(&StateId(0)), Some(&1));
        }
        if let Some(axis) = expected["axis"].as_str() {
            let from = positions["Source"];
            let to = positions["Target"];
            assert!(
                match axis {
                    "left" => to.x < from.x,
                    "down" => to.y > from.y,
                    "up" => to.y < from.y,
                    _ => unreachable!(),
                },
                "{from:?} -> {to:?}"
            );
            assert_eq!(arrows, 1);
        }
        if let Some(empty_divider) = expected["empty_divider"].as_bool() {
            assert_eq!(dividers.contains_key(&StateId(0)), empty_divider);
            assert_eq!(dividers.get(&StateId(1)), Some(&1));
            assert_eq!(arrows, 1);
        }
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

#[test]
fn class_and_er_render_source_linked_endpoint_shapes_and_labels() {
    use diagrs::{
        graphics::Color,
        structural::{
            presentation::uml::ClassObject,
            uml::class::{Class, ClassifierKind},
        },
    };

    let mut inputs = include_str!("../../plantuml-baseline/cases/class-er/input.puml")
        .split("@enduml")
        .map(|block| block.trim().strip_prefix("@startuml").unwrap_or("").trim());
    let (block, rendered) = render(inputs.next().unwrap());
    let class = block.model::<Class>().unwrap();
    let view = rendered.view::<Diagram<ClassObject>>().unwrap();
    let placement = rendered.placement::<PlacedGraph>().unwrap();

    let spot_owner = ClassObject::Classifier(class.graph().elements()[0].id);
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    assert!(svg.contains("#58bfa2"));
    let xml = roxmltree::Document::parse(svg).unwrap();
    let labels: Vec<_> = xml
        .descendants()
        .filter(|node| node.has_tag_name("title"))
        .filter_map(|node| node.text())
        .collect();
    for label in ["Q", "«dispatch»", "0..*", "many", "1"] {
        assert!(labels.contains(&label), "{labels:?}");
    }
    assert!(rendered.scene.items.iter().any(|item| {
        item.occurrence.and_then(|id| view.object(id)) == Some(&spot_owner)
            && matches!(item.paint, Paint::StyledPath { .. } | Paint::Path { .. })
    }));
    for relation in class.graph().relations() {
        let text_bounds: Vec<_> = rendered
            .scene
            .items
            .iter()
            .filter_map(|item| {
                let association = item.occurrence.and_then(|id| view.object(id));
                if association != Some(&ClassObject::Relation(relation.id)) {
                    return None;
                }
                let Paint::Text { origin, text, .. } = &item.paint else {
                    return None;
                };
                Some((*origin, text.size))
            })
            .collect();
        let [first, second, main] = text_bounds.as_slice() else {
            panic!("expected two endpoint labels and a main label");
        };
        for (start, size) in [first, second] {
            let (origin, main_size) = main;
            assert!(
                start.x + size.width <= origin.x
                    || origin.x + main_size.width <= start.x
                    || start.y + size.height <= origin.y
                    || origin.y + main_size.height <= start.y,
                "endpoint and main label overlap"
            );
        }
        let paths = rendered
            .scene
            .items
            .iter()
            .filter_map(|item| {
                let id = item.occurrence?;
                if view.object(id) != Some(&ClassObject::Relation(relation.id)) {
                    return None;
                }
                assert_eq!(view.origin(id), Some(&relation.origin));
                let Paint::Path {
                    commands,
                    fill: Some(fill),
                    stroke: Some(stroke),
                } = &item.paint
                else {
                    return None;
                };
                assert_eq!(fill, stroke);
                Some((id, commands.as_slice()))
            })
            .collect::<Vec<_>>();
        let [(
            id,
            [PathCommand::Move(tip), PathCommand::Line(_), PathCommand::Line(_), PathCommand::Line(_), PathCommand::Close],
        )] = paths.as_slice()
        else {
            panic!("expected one filled diamond for each composition");
        };
        assert_eq!(Some(tip), placement.edges[id].route.first());
    }

    let (block, rendered) = render(inputs.next().unwrap());
    let entity = block.model::<Class>().unwrap();
    let view = rendered.view::<Diagram<ClassObject>>().unwrap();
    assert_eq!(entity.graph().elements()[0].kind, ClassifierKind::Entity);
    let mandatory = ClassObject::Member(entity.members()[0].id);
    assert!(rendered.scene.items.iter().any(|item| {
        item.occurrence.and_then(|id| view.object(id)) == Some(&mandatory)
            && matches!(&item.paint, Paint::Path { commands, fill: Some(Color(..)), .. }
                if commands.iter().any(|step| matches!(step, PathCommand::Cubic(..))))
    }));
    for (relation, (lines, circles)) in entity.graph().relations().iter().zip([
        ([2, 3], 1),
        ([4, 2], 1),
        ([2, 2], 1),
        ([3, 4], 1),
        ([3, 3], 0),
    ]) {
        let mut endings = Vec::new();
        let mut circle_count = 0;
        let mut dashed = false;
        for item in &rendered.scene.items {
            let Some(id) = item.occurrence else { continue };
            if view.object(id) != Some(&ClassObject::Relation(relation.id)) {
                continue;
            }
            assert_eq!(view.origin(id), Some(&relation.origin));
            let commands = match &item.paint {
                Paint::Path { commands, .. } => commands,
                Paint::StyledPath { commands, dash, .. } => {
                    dashed |= dash.is_some();
                    commands
                }
                _ => continue,
            };
            if matches!(commands.last(), Some(PathCommand::Close))
                && commands
                    .iter()
                    .any(|step| matches!(step, PathCommand::Cubic(..)))
            {
                circle_count += 1;
            } else {
                let moves = commands
                    .iter()
                    .filter(|step| matches!(step, PathCommand::Move(_)))
                    .count();
                if moves > 1 {
                    endings.push(moves);
                }
            }
        }
        assert_eq!(endings, lines);
        assert_eq!(circle_count, circles);
        assert_eq!(dashed, relation.label.as_deref() == Some("retries"));
    }
}

#[test]
fn classifier_spots_and_member_icons_follow_their_roles() {
    use diagrs::{
        graphics::Color,
        structural::{
            presentation::uml::ClassObject,
            uml::class::{Class, MemberKind, Visibility},
        },
    };
    let source = r#"class Ledger <<service boundary>> {
 +count: int
 -serial: String
 #credit: int
 ~currency: String
 memo: String
 +submit()
 -validate()
 #reserve()
 ~log()
}
abstract class Contract
interface Observer
enum Phase
entity Revision
class Custom <<(X,#FFDD66) specialist>>
interface Hidden
hide Hidden circle"#;
    let (block, rendered) = render(source);
    block.validate_strict().unwrap();
    let model = block.model::<Class>().unwrap();
    let view = rendered.view::<Diagram<ClassObject>>().unwrap();
    let items = |owner| {
        rendered
            .scene
            .items
            .iter()
            .filter(move |item| item.occurrence.and_then(|id| view.object(id)) == Some(&owner))
    };
    for (node, expected) in model.graph().elements().iter().zip([
        Some(("C", Color(173, 209, 178))),
        Some(("A", Color(169, 220, 223))),
        Some(("I", Color(180, 167, 229))),
        Some(("E", Color(235, 147, 127))),
        Some(("E", Color(173, 209, 178))),
        Some(("X", Color(255, 221, 102))),
        None,
    ]) {
        let owner = ClassObject::Classifier(node.id);
        let labels: Vec<_> = items(owner)
            .filter_map(|item| match &item.paint {
                Paint::Text { text, .. } => Some(text.lines[0].text.as_str()),
                _ => None,
            })
            .collect();
        if let Some((letter, color)) = expected {
            assert!(labels.contains(&letter), "{labels:?}");
            assert!(items(owner).any(
                |item| matches!(item.paint, Paint::Path { fill: Some(fill), .. } if fill == color)
            ));
        } else {
            assert_eq!(labels, ["Hidden"]);
        }
    }
    let card = ClassObject::Classifier(model.graph().elements()[0].id);
    let center = |label| {
        items(card)
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. } if text.lines[0].text == label => {
                    Some((origin.x + text.size.width / 2.0, origin.y))
                }
                _ => None,
            })
            .unwrap()
    };
    let title = center("Ledger");
    let stereotype = center("«service boundary»");
    assert!((title.0 - stereotype.0).abs() < 1e-6 && stereotype.1 < title.1);
    let mut column = None;
    for member in model.members() {
        let owner = ClassObject::Member(member.id);
        let x = items(owner)
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. } => {
                    assert!(text.lines[0].text.starts_with(&member.name));
                    Some(origin.x)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(x, *column.get_or_insert(x));
        if let Some(visibility) = member.visibility {
            let ink = match visibility {
                Visibility::Public => Color(3, 128, 72),
                Visibility::Private => Color(200, 41, 48),
                Visibility::Protected => Color(179, 141, 34),
                Visibility::Package => Color(25, 99, 160),
            };
            assert!(items(owner).any(|item| matches!(item.paint,
                Paint::Path { fill, stroke: Some(stroke), .. }
                if stroke == ink && fill.is_some() == (member.kind == MemberKind::Operation)
            )));
        }
    }
    let (_, text_mode) = render(&format!("skinparam classAttributeIconSize 0\n{source}"));
    let svg = std::str::from_utf8(&text_mode.artifact.bytes).unwrap();
    assert!(
        svg.contains("<title>+submit()</title>") && svg.contains("<title>-serial : String</title>")
    );
    assert!(!svg.contains("#038048") && !svg.contains("#c82930"));
}

#[test]
fn hiding_a_spotted_interfaces_stereotype_keeps_its_spot() {
    use diagrs::structural::uml::class::Class;
    let (block, rendered) = render(
        "hide stereotype\nclass Rack\ninterface Link <<(L,LightBlue) service>>\nRack ..|> Link",
    );
    let model = block.model::<Class>().unwrap();
    let interface = &model.graph().elements()[1];
    assert_eq!(model.stereotypes(interface.id), ["service"]);
    assert_eq!(model.spot(interface.id).unwrap().letter, 'L');
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    let xml = roxmltree::Document::parse(svg).unwrap();
    let labels: Vec<_> = xml
        .descendants()
        .filter(|node| node.has_tag_name("title"))
        .filter_map(|node| node.text())
        .collect();
    assert!(labels.contains(&"Link") && labels.contains(&"L"));
    assert!(!labels.contains(&"«service»") && !labels.contains(&"«interface»"));
    assert!(svg.contains("#add8e6"));
}

#[test]
fn horizontal_multiplicities_have_measured_clearance() {
    use diagrs::{
        graphics::Rect,
        structural::{presentation::uml::ClassObject, uml::class::Class},
    };
    let (block, rendered) = render(
        "!pragma layout elk\nleft to right direction\nclass A\nclass B\nA \"one or none\" -- \"one or more\" B : owns",
    );
    let model = block.model::<Class>().unwrap();
    let relation = model.graph().relations()[0].id;
    let view = rendered.view::<Diagram<ClassObject>>().unwrap();
    let placement = rendered.placement::<PlacedGraph>().unwrap();
    let labels: Vec<_> = rendered
        .scene
        .items
        .iter()
        .filter_map(|item| {
            let id = item.occurrence?;
            if view.object(id) != Some(&ClassObject::Relation(relation)) {
                return None;
            }
            let Paint::Text { origin, text, .. } = &item.paint else {
                return None;
            };
            Some((
                id,
                Rect {
                    origin: *origin,
                    size: text.size,
                },
            ))
        })
        .collect();
    let [(id, source), (_, target), (_, main)] = labels.as_slice() else {
        panic!("expected two endpoints and the main label");
    };
    let node_bounds: Vec<_> = placement
        .nodes
        .iter()
        .filter_map(|(&id, node)| {
            matches!(view.object(id), Some(ClassObject::Classifier(_))).then_some(node.bounds)
        })
        .collect();
    assert_eq!(node_bounds.len(), 2);
    assert_eq!(
        placement.endpoint_labels[id],
        [Some(source.origin), Some(target.origin)]
    );
    let route = &placement.edges[id].route;
    assert!(
        source.origin.x < target.origin.x,
        "endpoint labels {source:?}, {target:?}, cards {node_bounds:?}, route {route:?}"
    );
    let overlaps = |a: Rect, b: Rect| {
        a.origin.x < b.origin.x + b.size.width
            && b.origin.x < a.origin.x + a.size.width
            && a.origin.y < b.origin.y + b.size.height
            && b.origin.y < a.origin.y + a.size.height
    };
    for (label, other) in [(source, target), (source, main), (target, main)] {
        assert!(!overlaps(*label, *other), "{label:?} overlaps {other:?}");
    }
    for label in [source, target] {
        assert!(node_bounds.iter().all(|node| !overlaps(*label, *node)));
    }
}

#[test]
fn implicit_classifiers_use_the_class_cascade_and_authored_package() {
    use diagrs::{structural::uml::class::Class, UmlPresentation};
    let body = "skinparam classBackgroundColor #ee1234\npackage Parcel {\n  together {\n    Wrap *-- Tag\n  }\n}";
    let (block, rendered) = render(body);
    let class = block.model::<Class>().unwrap();
    let package = class.packages()[0].id;
    let ids: Vec<_> = class
        .graph()
        .elements()
        .iter()
        .map(|node| node.id)
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.iter().all(|&id| class.package_of(id) == Some(package)));
    let presentation = block.presentation::<UmlPresentation>().unwrap();
    assert_eq!(presentation.groups[0].members.len(), 2);
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    assert_eq!(svg.matches("fill=\"#ee1234\"").count(), 2);
    assert!(svg.contains("<title>Wrap</title>") && svg.contains("<title>Tag</title>"));
    let (_, hidden) = render(&format!("{body}\nhide Parcel"));
    let svg = std::str::from_utf8(&hidden.artifact.bytes).unwrap();
    assert!(!svg.contains("<title>Wrap</title>") && !svg.contains("<title>Tag</title>"));
}

#[test]
fn class_sections_and_object_composition_render_in_semantic_order() {
    use diagrs::{
        structural::{
            presentation::uml::ClassObject,
            uml::{class, object},
        },
        UmlPresentation,
    };

    let mut bodies = include_str!("../../plantuml-baseline/cases/structural-input-gaps/input.puml")
        .split_terminator("@enduml")
        .filter_map(|block| block.trim().split_once('\n'))
        .map(|(_, body)| body.trim_end());
    let (block, class_render) = render(bodies.next().unwrap());
    let class = block.model::<class::Class>().unwrap();
    let view = class_render.view::<Diagram<ClassObject>>().unwrap();
    let mut previous = f64::NEG_INFINITY;
    let mut blank_rule_y = None;
    for member in class.members() {
        let items: Vec<_> = class_render
            .scene
            .items
            .iter()
            .filter(|item| {
                item.occurrence.and_then(|id| view.object(id))
                    == Some(&ClassObject::Member(member.id))
            })
            .collect();
        if !member.name.is_empty() {
            let text_y = items
                .iter()
                .find_map(|item| match &item.paint {
                    Paint::Text { origin, .. } => Some(origin.y),
                    _ => None,
                })
                .expect("visible row or section caption");
            assert!(
                text_y > previous,
                "caption and member rows must follow authored order"
            );
            if let Some(rule_y) = blank_rule_y.take() {
                assert!(
                    rule_y < text_y,
                    "the blank rule must precede the following row"
                );
            }
            previous = text_y;
        }
        if member.name.is_empty() {
            let rule_y = items
                .iter()
                .find_map(|item| match &item.paint {
                    Paint::Path { commands, .. } | Paint::StyledPath { commands, .. } => {
                        match commands.first() {
                            Some(PathCommand::Move(point)) => Some(point.y),
                            _ => None,
                        }
                    }
                    _ => None,
                })
                .expect("visible blank divider");
            assert!(
                rule_y > previous,
                "the blank rule must follow the preceding row"
            );
            blank_rule_y = Some(rule_y);
        }
        if let Some(rule) = member.details.section_rule {
            let rule_segments = items
                .iter()
                .filter(|item| matches!(item.paint, Paint::Path { .. } | Paint::StyledPath { .. }))
                .count();
            let lines = if rule == class::SectionRule::Double {
                2
            } else {
                1
            };
            assert_eq!(
                rule_segments,
                lines * if member.name.is_empty() { 1 } else { 2 }
            );
            if rule == class::SectionRule::Dotted {
                assert!(items
                    .iter()
                    .any(|item| matches!(item.paint, Paint::StyledPath { dash: Some(_), .. })));
            }
        }
    }

    let (block, object_render) = render(bodies.next().unwrap());
    let model = block.model::<object::Object>().unwrap();
    let relation = &model.graph().relations()[0];
    let view = object_render
        .view::<Diagram<GraphObject<object::ElementKind, object::RelationKind>>>()
        .unwrap();
    let placed = object_render.placement::<PlacedGraph>().unwrap();
    let (edge_id, diamond_tip) = object_render.scene.items.iter().find_map(|item| {
        let id = item.occurrence?;
        if view.object(id) != Some(&GraphObject::Relation(relation.id)) {
            return None;
        }
        let Paint::Path { commands, fill: Some(_), .. } = &item.paint else { return None };
        match commands.as_slice() {
            [PathCommand::Move(tip), PathCommand::Line(_), PathCommand::Line(_), PathCommand::Line(_), PathCommand::Close] => Some((id, tip)),
            _ => None,
        }
    }).expect("filled composition diamond");
    assert_eq!(Some(diamond_tip), placed.edges[&edge_id].route.first());
    assert!(placed.endpoint_labels[&edge_id].iter().all(Option::is_some));
    let svg = std::str::from_utf8(&object_render.artifact.bytes).unwrap();
    for label in [
        "<title>1</title>",
        "<title>loose parts</title>",
        "<title>phase : calibration on Monday</title>",
        "<title>reading missing</title>",
    ] {
        assert!(svg.contains(label), "{label}");
    }

    let (block, mixed_render) = render(bodies.next().unwrap());
    let model = block.model::<class::Class>().unwrap();
    let view = mixed_render.view::<Diagram<ClassObject>>().unwrap();
    let component = ClassObject::Classifier(model.graph().elements()[0].id);
    assert!(
        mixed_render
            .scene
            .items
            .iter()
            .filter(|item| {
                item.occurrence.and_then(|id| view.object(id)) == Some(&component)
                    && matches!(item.paint, Paint::Box { .. })
            })
            .count()
            >= 3,
        "component icon has a body and two tabs"
    );
    let styles = block.presentation::<UmlPresentation>().unwrap();
    let edge = &model.graph().relations()[0];
    assert_eq!(
        styles.relation_directions[&edge.id.index()],
        diagrs::Direction::Right
    );
    assert_eq!(
        styles.connector_styles[&edge.origin]
            .stroke
            .as_ref()
            .unwrap()
            .value,
        [0, 0, 255]
    );

    let (_, entity_render) = render(bodies.nth(1).unwrap());
    let svg = std::str::from_utf8(&entity_render.artifact.bytes).unwrap();
    assert!(svg.contains("<title>Conditions</title>"));
    assert!(svg.contains("stroke-dasharray="));
}

#[test]
fn member_text_ending_in_a_brace_leaves_later_visibility_directives_active() {
    for body in [
        "class Draft {\ntext ending with {\n}\nhide Draft\nclass Published",
        "object Draft {\nstatus = text ending with {\n}\nhide Draft\nobject Published",
    ] {
        let (_, rendered) = render(body);
        let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
        assert!(svg.contains("<title>Published</title>"));
        assert!(!svg.contains("<title>Draft</title>"));
    }
}

#[test]
fn residual_class_rows_and_object_decorations_render_at_their_semantic_ends() {
    use diagrs::structural::{
        presentation::uml::ClassObject,
        uml::{class, object},
    };

    let mut bodies = include_str!("../../plantuml-baseline/cases/class-object-residual/input.puml")
        .split_terminator("@enduml")
        .filter_map(|block| block.trim().split_once('\n'))
        .map(|(_, body)| body.trim_end());
    let (block, rendered) = render(bodies.next().unwrap());
    let class = block.model::<class::Class>().unwrap();
    let view = rendered.view::<Diagram<ClassObject>>().unwrap();
    for classifier in class.graph().elements() {
        let mut previous = f64::NEG_INFINITY;
        for member in class.members_of(classifier.id) {
            let item = rendered.scene.items.iter().find(|item| {
                item.occurrence.and_then(|id| view.object(id))
                    == Some(&ClassObject::Member(member.id))
                    && matches!(item.paint, Paint::Text { .. })
            });
            let Some(Paint::Text { origin, .. }) = item.map(|item| &item.paint) else {
                panic!("missing visible member {:?}", member.name);
            };
            assert!(
                origin.y > previous,
                "member rows must follow authored order"
            );
            previous = origin.y;
        }
    }
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    for label in [
        "historic: Flag",
        "launch(Code)",
        "raw fields",
        "****",
        "caption:",
    ] {
        assert!(svg.contains(&format!("<title>{label}</title>")), "{label}");
    }
    let (_, database) = render(bodies.next().unwrap());
    let svg = std::str::from_utf8(&database.artifact.bytes).unwrap();
    assert!(svg.contains("fill=\"#ffd700\"") && svg.contains("<title>Harbor store</title>"));

    let (block, rendered) = render(bodies.nth(3).unwrap());
    let model = block.model::<object::Object>().unwrap();
    type View = Diagram<GraphObject<object::ElementKind, object::RelationKind>>;
    let view = rendered.view::<View>().unwrap();
    let placement = rendered.placement::<PlacedGraph>().unwrap();
    for relation in model
        .graph()
        .relations()
        .iter()
        .filter(|relation| relation.kind != object::RelationKind::DirectedLink)
    {
        let filled = relation.kind == object::RelationKind::DirectedComposition;
        let expected = GraphObject::Relation(relation.id);
        let mut diamond = None;
        let mut arrow = None;
        let mut labels = Vec::new();
        for item in &rendered.scene.items {
            let Some(id) = item.occurrence else { continue };
            if view.object(id) != Some(&expected) {
                continue;
            }
            assert_eq!(view.origin(id), Some(&relation.origin));
            match &item.paint {
                Paint::Path {
                    commands,
                    fill: Some(fill),
                    stroke: Some(stroke),
                    ..
                } => {
                    if let [PathCommand::Move(tip), PathCommand::Line(_), PathCommand::Line(_), PathCommand::Line(_), PathCommand::Close] =
                        commands.as_slice()
                    {
                        assert_eq!(
                            fill == stroke,
                            filled,
                            "diamond fill must match the relation kind"
                        );
                        assert!(diamond.replace((id, tip)).is_none());
                    }
                }
                Paint::Path {
                    commands,
                    fill: None,
                    ..
                } => {
                    if let [PathCommand::Move(_), PathCommand::Line(tip), PathCommand::Line(_)] =
                        commands.as_slice()
                    {
                        if Some(tip) == placement.edges[&id].route.last() {
                            arrow = Some(id);
                        }
                    }
                }
                Paint::Text { origin, .. } => labels.push(*origin),
                _ => {}
            }
        }
        let (edge, tip) = diamond.expect("expected a diamond");
        assert_eq!(Some(tip), placement.edges[&edge].route.first());
        assert_eq!(
            arrow,
            (relation.kind != object::RelationKind::Aggregation).then_some(edge)
        );
        let positions = placement.endpoint_labels[&edge];
        assert_eq!(labels[..2], positions.map(Option::unwrap));
    }
    let (_, recovered) = render(bodies.nth(1).unwrap());
    let svg = std::str::from_utf8(&recovered.artifact.bytes).unwrap();
    assert!(svg.contains("<title>Pier</title>") && svg.contains("<title>Ferry</title>"));
}

#[test]
fn class_dispatch_renders_mixed_shapes_links_and_legend_only_blocks() {
    use diagrs::{
        graphics::{Color, PathFill},
        structural::{presentation::uml::ClassObject, uml::class},
    };

    let bodies: Vec<_> = include_str!("../../plantuml-baseline/cases/class-dispatch/input.puml")
        .split_terminator("@enduml")
        .filter_map(|block| block.trim().split_once('\n'))
        .map(|(_, body)| body.trim_end())
        .collect();
    for index in 0..8 {
        let (block, rendered) = render(bodies[index]);
        #[cfg(feature = "classic-layout")]
        assert_eq!(rendered.engine, "graphviz-rust");
        assert!(rendered.warnings.is_empty(), "{:?}", rendered.warnings);
        let model = block.model::<class::Class>().unwrap();
        let view = rendered.view::<Diagram<ClassObject>>().unwrap();
        let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
        let xml = roxmltree::Document::parse(svg).unwrap();
        let titles: Vec<_> = xml
            .descendants()
            .filter(|n| n.has_tag_name("title"))
            .filter_map(|n| n.text())
            .collect();
        let labels: &[&str] = match index {
            0 => &["Seed vault", "Seed inventory", "lot", "stores"],
            1 => &["Label", "Meaning", "Stored", "Available"],
            2 => &[
                "Palette index",
                "teinté",
                "Deep blue",
                "Brush settings",
                "fill=even",
                "chooses",
            ],
            3 => &[
                "Trail register",
                "north",
                "Pine ridge",
                "Route notes",
                "status",
                "Open",
            ],
            4 => &["Code", "Status", "Provisional"],
            5 => &[
                "Parcel",
                "In transit",
                "updates",
                "Check label",
                "Sorting arm",
                "Scan cache",
            ],
            6 => &["Packing data", "Crate inventory", "Crate buffer", "stages"],
            7 => &[
                "Inspection cabinet",
                "Packing bench",
                "Dispatch station",
                "Crate sample",
                "profile = Standard",
                "passes to",
            ],
            _ => unreachable!(),
        };
        for label in labels {
            assert!(
                titles.iter().any(|title| title.contains(label)),
                "missing {label} in {titles:?}"
            );
        }

        for classifier in model.graph().elements() {
            let (fill, curved) = match classifier.kind {
                class::ClassifierKind::Queue => (Color(173, 216, 230), true),
                class::ClassifierKind::Rectangle => (Color(144, 238, 144), false),
                _ => continue,
            };
            let shape = rendered
                .scene
                .items
                .iter()
                .find_map(|item| {
                    let id = item.occurrence?;
                    if view.object(id) != Some(&ClassObject::Classifier(classifier.id)) {
                        return None;
                    }
                    assert_eq!(view.origin(id), Some(&classifier.origin));
                    match &item.paint {
                        Paint::Path {
                            commands,
                            fill: Some(color),
                            ..
                        }
                        | Paint::StyledPath {
                            commands,
                            fill: Some(PathFill::Solid(color)),
                            ..
                        } if *color == fill => Some(commands),
                        _ => None,
                    }
                })
                .expect("missing source-linked, filled shape");
            assert_eq!(
                shape
                    .iter()
                    .any(|command| matches!(command, PathCommand::Cubic(..))),
                curved
            );
        }

        for link in model.enclosure_relations() {
            let rendered_paths = rendered
                .scene
                .items
                .iter()
                .filter(|item| {
                    let Some(id) = item.occurrence else {
                        return false;
                    };
                    if view.object(id) != Some(&ClassObject::EnclosureRelation(link.id)) {
                        return false;
                    }
                    assert_eq!(view.origin(id), Some(&link.origin));
                    matches!(item.paint, Paint::Path { .. } | Paint::StyledPath { .. })
                })
                .count();
            if link.label.is_some() {
                assert!(
                    rendered_paths >= 2,
                    "expected the enclosure edge and arrowhead"
                );
            } else {
                assert_eq!(rendered_paths, 0, "hidden enclosure link must stay hidden");
            }
        }

        for relation in model
            .graph()
            .relations()
            .iter()
            .filter(|relation| relation.kind == class::RelationKind::BidirectionalAssociation)
        {
            let arrows = rendered.scene.items.iter().filter(|item| {
                let Some(id) = item.occurrence else { return false };
                if view.object(id) != Some(&ClassObject::Relation(relation.id)) {
                    return false;
                }
                assert_eq!(view.origin(id), Some(&relation.origin));
                matches!(&item.paint, Paint::Path { commands, .. }
                    if matches!(commands.as_slice(), [PathCommand::Move(_), PathCommand::Line(_), PathCommand::Line(_)]))
            }).count();
            assert_eq!(arrows, 2, "one arrowhead at each authored end");
        }
    }
}
