use diagrs::{
    activity::{self, Activity},
    inspection::{InspectionVersion, InspectionView},
    plantuml::{ast, Document, PlantUml, NOTATION},
    sequence, state, structural, timing, Application, Block, Diagnostic, DiagnosticKind, Frontend,
    Origin, SourceFile,
};
use serde_json::{json, Value};

const ACTIVITY: &str = include_str!("../../plantuml-baseline/cases/activity-flow/input.puml");
const STATE: &str = include_str!("../../plantuml-baseline/cases/state-transitions/input.puml");
const TIMING: &str = include_str!("../../plantuml-baseline/cases/timing-events/input.puml");
const MIXED: &str = include_str!("../../plantuml-baseline/cases/m8-mixed/input.puml");

fn app() -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_family::<Activity>().unwrap();
    app.register_family::<state::StateMachine>().unwrap();
    app.register_family::<timing::Timing>().unwrap();
    app.register_family::<sequence::Sequence>().unwrap();
    app.register_family::<structural::Structural>().unwrap();
    app
}

fn source_facts(case: &str, block: usize) -> Value {
    let expectation = match case {
        "activity" => include_str!("../../plantuml-baseline/cases/activity-flow/expected.json"),
        "state" => include_str!("../../plantuml-baseline/cases/state-transitions/expected.json"),
        "timing" => include_str!("../../plantuml-baseline/cases/timing-events/expected.json"),
        _ => unreachable!(),
    };
    serde_json::from_str::<Value>(expectation).unwrap()["blocks"][block]["facts"]["model"].clone()
}

#[test]
fn activity_fixture_exposes_source_linked_styles_with_analysis() {
    let source = SourceFile::new(
        "activity-style.puml",
        include_str!("../../plantuml-baseline/cases/activity-style/input.puml"),
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let style = block.presentation::<activity::Presentation>().unwrap();
    for (property, color, authored) in [
        (
            &style.action.fill,
            [239, 246, 255],
            "BackgroundColor #eff6ff",
        ),
        (&style.action.stroke, [37, 99, 235], "BorderColor #2563eb"),
        (&style.action.text, [30, 58, 138], "FontColor #1e3a8a"),
        (
            &style.diamond.fill,
            [254, 243, 199],
            "BackgroundColor #fef3c7",
        ),
        (&style.arrow.stroke, [29, 78, 216], "ArrowColor #1d4ed8"),
    ] {
        let value = property.as_ref().unwrap();
        assert_eq!(value.value, color);
        assert_eq!(source.slice(value.origin.location()), Some(authored));
    }
}

#[test]
fn activity_branches_join_with_origins_in_both_syntaxes() {
    let source = SourceFile::new("activity.puml", ACTIVITY);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 2);
    for (index, block) in blocks.iter().enumerate() {
        use activity::NodeKind::*;
        block.validate_strict().unwrap();
        let model = block.model::<Activity>().unwrap();
        let expected = source_facts("activity", index);
        let action = |id: activity::NodeId| {
            let Action(label) = &model.nodes[id.0].kind else {
                panic!("expected action");
            };
            label
        };
        let actions: Vec<_> = model
            .nodes
            .iter()
            .filter_map(|node| match &node.kind {
                Action(label) => Some(label),
                _ => None,
            })
            .collect();
        assert_eq!(json!(actions), expected["actions"]);
        let decision = activity::NodeId(2);
        let Decision(condition) = &model.nodes[decision.0].kind else {
            panic!("expected decision");
        };
        assert_eq!(json!(condition), expected["decision"]);
        assert_eq!(
            source.slice(model.nodes[decision.0].origin.location()),
            Some(if index == 0 {
                "if (approved?) then (yes)"
            } else {
                "if \"approved?\" then"
            })
        );
        let branches: Vec<_> = model
            .outgoing(decision)
            .map(|flow| {
                let label_origin = source
                    .slice(flow.label_origin.as_ref().unwrap().location())
                    .unwrap();
                assert!(label_origin.contains(flow.label.as_ref().unwrap()));
                assert_eq!(
                    source.slice(flow.origin.location()),
                    source.slice(model.nodes[flow.to.0].origin.location())
                );
                json!([flow.label, action(flow.to)])
            })
            .collect();
        assert_eq!(json!(branches), expected["branches"]);
        let merge = activity::NodeId(5);
        assert_eq!(model.nodes[merge.0].kind, Merge);
        assert_eq!(
            source.slice(model.nodes[merge.0].origin.location()),
            Some("endif")
        );
        let [first, second] = model.incoming(merge).collect::<Vec<_>>()[..] else {
            panic!("expected two exits");
        };
        let next = model.outgoing(merge).next().unwrap();
        assert_eq!(
            json!([[action(first.from), action(second.from), action(next.to)]]),
            expected["joins"]
        );
        assert_eq!(
            model.nodes[model.outgoing(next.to).next().unwrap().to.0].kind,
            End
        );
    }
    let document = Document::scan(&source);
    let expanded = document
        .expand(1, &diagrs::plantuml::BundledLibraries)
        .unwrap();
    let ast = expanded.parse();
    assert_eq!(ast.diagram_kind(), ast::DiagramKind::Activity);
    let first = &ast.nodes()[0];
    assert!(matches!(
        first.kind,
        ast::NodeKind::Activity(ast::activity::Command::LegacyFlow { starts: true, .. })
    ));
    assert_eq!(
        source.slice(expanded.origin(&first.span).unwrap().location()),
        Some("(*) --> \"Review\"")
    );
}

#[test]
fn state_transitions_are_scoped_ordered_and_located() {
    use state::{Endpoint, StateId, StateMachine};
    let source = SourceFile::new("state.puml", STATE);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let model = blocks[0].model::<StateMachine>().unwrap();
    let (parent, state) = model.children(None).next().unwrap();
    assert_eq!(parent, StateId(0));
    assert_eq!(
        source.slice(state.origin.location()),
        Some("state Session {")
    );
    let names: Vec<_> = model
        .children(Some(parent))
        .map(|(_, state)| &state.name)
        .collect();
    let expected = source_facts("state", 0);
    assert_eq!(json!(names), expected["containment"][&state.name]);
    let name = |endpoint| match endpoint {
        Endpoint::State(id) => model.states[id.0].name.clone(),
        Endpoint::Initial(Some(id)) => format!("{} initial", model.states[id.0].name),
        Endpoint::Final(Some(id)) => format!("{} final", model.states[id.0].name),
        _ => panic!("expected scoped endpoint"),
    };
    let transitions: Vec<_> = model
        .transitions
        .iter()
        .map(|edge| {
            json!([
                name(edge.from),
                name(edge.to),
                edge.event,
                edge.guard,
                edge.action
            ])
        })
        .collect();
    assert_eq!(json!(transitions), expected["transitions"]);
    assert_eq!(
        source.slice(model.transitions[1].origin.location()),
        Some("Idle --> Active : open [allowed] / audit")
    );
}

#[test]
fn state_alias_orders_preserve_typed_endpoints_and_inspection() {
    use state::{Endpoint, StateId, StateMachine};

    let source = SourceFile::new(
        "state-alias-orders.puml",
        include_str!("../../plantuml-baseline/cases/state-alias-orders/input.puml"),
    );
    let application = app();
    let blocks = application.analyze(NOTATION, &source).unwrap();
    let inspect = |view| {
        application
            .inspect_versioned(NOTATION, &source, view, InspectionVersion::V2)
            .unwrap()
            .blocks
    };
    let portable_ast = inspect(InspectionView::Ast);
    let portable_model = inspect(InspectionView::Model);
    assert_eq!(blocks.len(), 2);
    let tray = StateId(1);
    let shoot = Endpoint::State(StateId(2));
    for (index, block) in blocks.iter().enumerate() {
        block.validate_strict().unwrap();
        let model = block.model::<StateMachine>().unwrap();
        let ast = portable_ast[index].block.data.as_ref().unwrap();
        let portable = portable_model[index].block.data.as_ref().unwrap();
        assert_eq!(model.states.len(), 3);
        for (id, (node, alias, name, parent)) in [
            (0, "is", "Pétal outdoors", None),
            (1, "Tray", "Seed tray", None),
            (3, "Shoot", "Fresh as dew", Some(tray)),
        ]
        .into_iter()
        .enumerate()
        {
            let state = &model.states[id];
            assert_eq!(state.alias.as_deref(), Some(alias));
            assert_eq!(state.name, name);
            assert_eq!(state.parent, parent);
            assert!(!state.implicit);
            let suffix = if id == tray.0 { " {" } else { "" };
            let declaration = if index == 0 {
                format!("state {alias} as \"{name}\"{suffix}")
            } else {
                format!("state \"{name}\" as {alias}{suffix}")
            };
            let origin = diagrs_core::inspection::origin(&state.origin);
            assert_eq!(
                source.slice(&state.origin.authored),
                Some(declaration.as_str())
            );
            let syntax = &ast["nodes"][node];
            assert_eq!(syntax["text"], declaration);
            assert_eq!(syntax["syntax"]["command"]["alias"], alias);
            assert_eq!(syntax["syntax"]["command"]["name"], name);
            assert_eq!(syntax["origin"], origin);
            assert_eq!(portable["states"][id]["origin"], origin);
        }
        let petal = Endpoint::State(StateId(0));
        let edges = model
            .transitions
            .iter()
            .map(|edge| (edge.from, edge.to))
            .collect::<Vec<_>>();
        assert_eq!(
            edges,
            [
                (Endpoint::Initial(Some(tray)), shoot),
                (shoot, Endpoint::Final(Some(tray))),
                (Endpoint::Initial(None), petal),
                (petal, Endpoint::State(tray)),
            ]
        );
        for (id, (edge, authored)) in model
            .transitions
            .iter()
            .zip([
                "[*] --> Shoot : begin",
                "Shoot --> [*] : finish",
                "[*] --> is",
                "is --> Tray",
            ])
            .enumerate()
        {
            assert_eq!(source.slice(&edge.origin.authored), Some(authored));
            assert_eq!(
                portable["transitions"][id]["origin"],
                diagrs_core::inspection::origin(&edge.origin)
            );
        }
        assert_eq!(
            portable["transitions"][0]["to"],
            json!({"kind": "state", "id": 2})
        );
        assert_eq!(
            portable["transitions"][1]["from"],
            portable["transitions"][0]["to"]
        );
        assert_eq!(
            portable["transitions"][2]["to"],
            json!({"kind": "state", "id": 0})
        );
    }
    assert_eq!(
        without_locations(portable_model[0].block.data.as_ref().unwrap()),
        without_locations(portable_model[1].block.data.as_ref().unwrap())
    );
}

#[test]
fn residual_state_commands_keep_typed_facts_and_authored_origins() {
    use diagrs_core::Direction;
    use state::{Endpoint::State, StateId, StateMachine};

    let source = SourceFile::new(
        "state-residual.puml",
        include_str!("../../plantuml-baseline/cases/state-residual/input.puml"),
    );
    let application = app();
    let blocks = application.analyze(NOTATION, &source).unwrap();
    let inspect = |view| {
        application
            .inspect_versioned(NOTATION, &source, view, InspectionVersion::V2)
            .unwrap()
    };
    let ast = inspect(InspectionView::Ast);
    let portable = inspect(InspectionView::Model);
    let schema = jsonschema::validator_for(
        &serde_json::from_str(include_str!(
            "../../../crates/diagrs/schemas/inspection-v2.schema.json"
        ))
        .unwrap(),
    )
    .unwrap();
    for document in [&ast, &portable] {
        let value = serde_json::to_value(document).unwrap();
        assert!(
            schema.is_valid(&value),
            "{:?}",
            schema.iter_errors(&value).collect::<Vec<_>>()
        );
    }

    let described = blocks[0].model::<StateMachine>().unwrap();
    assert_eq!(described.states.len(), 1);
    let depot = &described.states[0];
    assert_eq!(depot.name, "Dépôt");
    assert_eq!(depot.alias.as_deref(), Some("S"));
    assert_eq!(
        source.slice(&depot.origin.authored),
        Some(r#"state S as "Dépôt""#)
    );
    assert_eq!(described.transitions[0].to, State(StateId(0)));
    let rows = ["intake: check seal", "dispatch: log parcel", "ready"];
    assert_eq!(depot.descriptions.len(), rows.len());
    let ast = ast.blocks[0].block.data.as_ref().unwrap();
    let facts = portable.blocks[0].block.data.as_ref().unwrap();
    for (index, (row, text)) in depot.descriptions.iter().zip(rows).enumerate() {
        let authored = format!("S : {text}");
        assert_eq!(row.text, text);
        assert_eq!(source.slice(&row.origin.authored), Some(authored.as_str()));
        let origin = diagrs_core::inspection::origin(&row.origin);
        assert_eq!(
            facts["states"][0]["descriptions"][index],
            json!({"text": text, "origin": origin})
        );
        let node = &ast["nodes"][index + 1];
        assert_eq!(node["origin"], origin);
        assert_eq!(
            node["syntax"]["command"],
            json!({"kind": "description", "state": "S", "text": text})
        );
    }
    assert!(blocks[1].model::<StateMachine>().unwrap().states[0]
        .descriptions
        .is_empty());

    for (index, authored, direction) in [
        (
            2,
            "Source -L-> Target : deliver [sealed] / log",
            Some(Direction::Left),
        ),
        (3, "Source --> Target : deliver [sealed] / log", None),
        (9, "Target <L- Source : deliver", Some(Direction::Left)),
        (11, "Source -L-> Target", Some(Direction::Left)),
    ] {
        let model = blocks[index].model::<StateMachine>().unwrap();
        let edge = &model.transitions[0];
        assert_eq!((edge.from, edge.to), (State(StateId(0)), State(StateId(1))));
        assert_eq!(edge.direction, direction);
        assert_eq!(edge.event.as_deref(), (index != 11).then_some("deliver"));
        assert_eq!(edge.guard.as_deref(), (index < 9).then_some("sealed"));
        assert_eq!(edge.action.as_deref(), (index < 9).then_some("log"));
        assert_eq!(source.slice(&edge.origin.authored), Some(authored));
        let fact = &portable.blocks[index].block.data.as_ref().unwrap()["transitions"][0];
        assert_eq!(
            fact.get("direction"),
            direction.map(|_| json!("left")).as_ref()
        );
        assert_eq!(
            fact["origin"],
            diagrs_core::inspection::origin(&edge.origin)
        );
    }

    for (index, command, hide) in [
        (4, "hide empty description", true),
        (5, "show empty description", false),
    ] {
        let block = &blocks[index];
        let model = block.model::<StateMachine>().unwrap();
        assert_eq!(model.states.len(), 2);
        assert_eq!(model.states[1].descriptions[0].text, "contents: parcels");
        assert_eq!(model.transitions.len(), 1);
        let view = block.presentation::<state::Presentation>().unwrap();
        assert!(view.hidden_states.is_empty());
        let rule = view.hide_empty_description.as_ref().unwrap();
        assert_eq!(rule.value, hide);
        assert_eq!(source.slice(&rule.origin.authored), Some(command));
    }

    let keywords = blocks[12].model::<StateMachine>().unwrap();
    blocks[12].validate_strict().unwrap();
    assert_eq!(keywords.states.len(), 4);
    for (name, row, implicit) in [
        ("note", "initial: wait", true),
        ("skinparam", "{", false),
        ("title", "body: dispatch", false),
        ("hide", "reviewed", true),
    ] {
        let state = keywords
            .states
            .iter()
            .find(|state| state.name == name)
            .unwrap();
        assert_eq!(state.implicit, implicit);
        assert_eq!(state.descriptions[0].text, row);
    }

    let nested = blocks[8].model::<StateMachine>().unwrap();
    assert_eq!(nested.states.len(), 3);
    assert_eq!(nested.states[1].alias.as_deref(), Some("T"));
    assert_eq!(nested.states[1].parent, Some(StateId(0)));
    assert!(!nested.states[1].implicit);
    assert_eq!(nested.states[1].descriptions[0].text, "planned: weigh");
    assert!(nested.states[2].implicit);
    assert_eq!(nested.states[2].parent, Some(StateId(0)));
    assert_eq!(
        source.slice(&nested.states[2].origin.authored),
        Some("Loose : pending")
    );
    assert_eq!(nested.transitions[0].to, State(StateId(2)));

    for (index, invalid) in [(6, "hide empty desc"), (10, "Source -sideways-> Target")] {
        assert!(blocks[index].model::<StateMachine>().is_some());
        let diagnostics = blocks[index].validate_strict().unwrap_err();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(
            source.slice(diagnostics[0].source.as_ref().unwrap()),
            Some(invalid)
        );
    }
    blocks[7].validate_strict().unwrap();
    assert!(blocks[7].model::<sequence::Sequence>().is_some());
}

#[test]
fn malformed_state_aliases_keep_located_diagnostics_and_valid_siblings() {
    use state::{Endpoint, StateId, StateMachine};

    let source = SourceFile::new(
        "state-alias-recovery.puml",
        include_str!("../../plantuml-baseline/cases/state-alias-recovery/input.puml"),
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    let [bare, missing, unclosed, embedded_quotes, sibling] = blocks.as_slice() else {
        panic!("expected five State blocks");
    };
    for (block, malformed) in [
        (bare, "state Bud as Bare"),
        (missing, "state Root as"),
        (unclosed, "state Stem as \"Unclosed"),
        (embedded_quotes, r#"state Leaf as "Inside \"quotes\"""#),
    ] {
        let errors = block.validate_strict().unwrap_err();
        let [error] = errors else {
            panic!("expected one diagnostic");
        };
        assert_eq!(error.kind, DiagnosticKind::Unsupported);
        assert_eq!(
            source.slice(error.source.as_ref().unwrap()),
            Some(malformed)
        );
        let model = block.model::<StateMachine>().unwrap();
        assert_eq!(model.states.len(), 1);
        assert_eq!(model.states[0].name, "Healthy");
        assert_eq!(model.transitions.len(), 1);
        assert_eq!(model.transitions[0].to, Endpoint::State(StateId(0)));
    }
    sibling.validate_strict().unwrap();
    let model = sibling.model::<StateMachine>().unwrap();
    assert_eq!(model.states.len(), 1);
    assert_eq!(model.states[0].name, "End of trail \\");
    assert_eq!(model.states[0].alias.as_deref(), Some("Bloom"));
    assert_eq!(model.transitions.len(), 1);
    assert_eq!(model.transitions[0].to, Endpoint::State(StateId(0)));
}

#[test]
fn state_style_without_terminal_nodes_keeps_uml_presentation() {
    let source = SourceFile::new(
        "state.puml",
        "@startuml\n<style>\nroot {\nLineColor #815529\n}\n</style>\nstate Alpha\n@enduml\n",
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    assert!(blocks[0]
        .presentation::<diagrs_core::UmlPresentation>()
        .is_some());
}

#[test]
fn timing_orders_changes_and_keeps_message_and_timestamp_origins() {
    use timing::{EventKind, LifelineId, Timing};
    let source = SourceFile::new("timing.puml", TIMING);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    assert!(blocks[0]
        .presentation::<diagrs_core::UmlPresentation>()
        .is_some());
    let model = blocks[0].model::<Timing>().unwrap();
    let expected = source_facts("timing", 0);
    for (index, lifeline) in model.lifelines.iter().enumerate() {
        let changes: Vec<_> = model
            .changes(LifelineId(index))
            .map(|event| {
                let EventKind::Change { state, .. } = &event.kind else {
                    panic!("expected state change");
                };
                assert_eq!(
                    source.slice(event.time_origin.location()).unwrap(),
                    format!("@{}", event.time.0)
                );
                assert_eq!(
                    source.slice(event.origin.location()).unwrap(),
                    format!("{} is {state}", lifeline.alias)
                );
                json!([event.time.0, state])
            })
            .collect();
        assert_eq!(json!(changes), expected["changes"][&lifeline.name]);
    }
    let messages: Vec<_> = model
        .events
        .iter()
        .filter_map(|event| {
            let EventKind::Message { from, to, label } = &event.kind else {
                return None;
            };
            assert_eq!(source.slice(event.time_origin.location()), Some("@10"));
            assert_eq!(
                source.slice(event.origin.location()),
                Some("C -> S : request")
            );
            Some(json!([
                event.time.0,
                model.lifelines[from.0].name,
                model.lifelines[to.0].name,
                label
            ]))
        })
        .collect();
    assert_eq!(json!(messages), expected["messages"]);
}

#[test]
fn mixed_blocks_preserve_ambiguous_arrows_and_recovery() {
    let source = SourceFile::new("mixed.puml", MIXED);
    let application = app();
    let blocks = application.analyze(NOTATION, &source).unwrap();
    let [state, behavior, timing, seq, component] = blocks.as_slice() else {
        panic!("expected five blocks");
    };
    let model = state.model::<state::StateMachine>().unwrap();
    state.validate_strict().unwrap();
    assert_eq!(model.transitions.len(), 2);
    assert_eq!(model.transitions[0].from, state::Endpoint::Initial(None));
    let model = behavior.model::<Activity>().unwrap();
    assert_eq!(model.nodes.len(), 6);
    assert_eq!(model.flows.len(), 2);
    assert_eq!(behavior.diagnostics().len(), 3);
    let problem = &behavior.diagnostics()[0];
    assert_eq!(problem.kind, DiagnosticKind::Unsupported);
    assert_eq!(source.slice(problem.source.as_ref().unwrap()), Some("fork"));
    assert!(behavior.validate_strict().is_err());
    let model = timing.model::<timing::Timing>().unwrap();
    assert_eq!(
        model
            .events
            .iter()
            .map(|event| event.time.0)
            .collect::<Vec<_>>(),
        [0, 20]
    );
    assert!(timing
        .diagnostics()
        .iter()
        .any(|problem| source.slice(problem.source.as_ref().unwrap()) == Some("@+5")));

    seq.validate_strict().unwrap();
    let seq = seq.model::<sequence::Sequence>().unwrap();
    assert_eq!(
        seq.participants
            .iter()
            .map(|participant| participant.name.as_str())
            .collect::<Vec<_>>(),
        ["state", "robust"]
    );
    assert_eq!(seq.activations.len(), 1);
    let labels: Vec<_> = seq
        .events
        .iter()
        .filter_map(|event| match &event.kind {
            sequence::EventKind::Message(message) => message.label.as_deref(),
            _ => None,
        })
        .collect();
    assert_eq!(labels, ["request --> [*]", "accepted", "retry"]);
    component.validate_strict().unwrap();
    assert_eq!(
        component
            .model::<structural::Structural>()
            .unwrap()
            .relations()
            .len(),
        1
    );

    let ast = application
        .inspect_versioned(
            NOTATION,
            &source,
            InspectionView::Ast,
            InspectionVersion::V2,
        )
        .unwrap();
    let state_data = ast.blocks[0].block.data.as_ref().unwrap();
    assert_eq!(state_data["diagram_kind"], "state");
    let first = &state_data["nodes"][0];
    assert_eq!(first["syntax"]["command"]["from"], "[*]");
    assert_eq!(first["text"], "[*] --> Idle");
    assert_eq!(first["origin"]["location"]["source_id"], "mixed.puml");
    for block in &ast.blocks {
        assert!(block.block.data.is_some());
    }

    let legacy = application
        .inspect(NOTATION, &source, InspectionView::Model)
        .unwrap();
    assert!(legacy.blocks[..3].iter().all(|block| block.data.is_none()));
    assert!(legacy.blocks[3..].iter().all(|block| block.data.is_some()));
    let legacy_ast = application
        .inspect(NOTATION, &source, InspectionView::Ast)
        .unwrap();
    let first = &legacy_ast.blocks[0].data.as_ref().unwrap()["nodes"][0];
    assert_eq!(first["syntax"]["kind"], "recovery");
    assert_eq!(first["text"], "[*] --> Idle");
    assert!(legacy_ast.blocks[0].diagnostics.is_empty());
}

struct Independent;

impl Frontend for Independent {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let span = source.full_span();
        let origin = Origin {
            authored: span.clone(),
            includes: vec![],
            invocations: vec![],
        };
        let activity = {
            use activity::{Node, NodeId, NodeKind::*};
            let nodes = [
                Start,
                Action("Review".into()),
                Decision("approved?".into()),
                Action("Ship".into()),
                Action("Revise".into()),
                Merge,
                Action("Record".into()),
                End,
            ]
            .into_iter()
            .map(|kind| Node {
                kind,
                origin: origin.clone(),
            })
            .collect();
            let flows = [
                (0, 1, None),
                (1, 2, None),
                (2, 3, Some("yes")),
                (2, 4, Some("no")),
                (3, 5, None),
                (4, 5, None),
                (5, 6, None),
                (6, 7, None),
            ]
            .into_iter()
            .map(|(from, to, label)| activity::Flow {
                from: NodeId(from),
                to: NodeId(to),
                label: label.map(str::to_owned),
                origin: origin.clone(),
                label_origin: label.map(|_| origin.clone()),
            })
            .collect();
            activity::Model { nodes, flows }
        };
        let state = {
            use state::{Endpoint::*, StateId};
            let session = Some(StateId(0));
            let states = [("Session", None), ("Idle", session), ("Active", session)]
                .into_iter()
                .map(|(name, parent)| state::State {
                    name: name.into(),
                    alias: None,
                    parent,
                    implicit: false,
                    origin: origin.clone(),
                    descriptions: Vec::new(),
                })
                .collect();
            let idle = State(StateId(1));
            let active = State(StateId(2));
            let transitions = [
                (Initial(session), idle, None, None, None),
                (idle, active, Some("open"), Some("allowed"), Some("audit")),
                (active, Final(session), Some("close"), None, None),
            ]
            .into_iter()
            .map(|(from, to, event, guard, action)| state::Transition {
                from,
                to,
                event: event.map(str::to_owned),
                guard: guard.map(str::to_owned),
                action: action.map(str::to_owned),
                direction: None,
                origin: origin.clone(),
            })
            .collect();
            state::Model {
                states,
                transitions,
            }
        };
        let timing = {
            use timing::{EventKind::*, LifelineId};
            let lifelines = [("Client", "C"), ("Server", "S")]
                .into_iter()
                .map(|(name, alias)| timing::Lifeline {
                    kind: if alias == "C" {
                        timing::LifelineKind::Robust
                    } else {
                        timing::LifelineKind::Concise
                    },
                    name: name.into(),
                    alias: alias.into(),
                    origin: origin.clone(),
                })
                .collect();
            let (client, server) = (LifelineId(0), LifelineId(1));
            let change = |lifeline, state: &str| Change {
                lifeline,
                state: state.into(),
            };
            let events = [
                (0, change(client, "Idle")),
                (0, change(server, "Ready")),
                (10, change(client, "Waiting")),
                (
                    10,
                    Message {
                        from: client,
                        to: server,
                        label: Some("request".into()),
                    },
                ),
                (20, change(server, "Busy")),
                (20, change(client, "Done")),
            ]
            .into_iter()
            .map(|(time, kind)| timing::Event {
                time: timing::Time(time),
                kind,
                origin: origin.clone(),
                time_origin: origin.clone(),
            })
            .collect();
            timing::Model { lifelines, events }
        };
        Ok(vec![
            Block::new::<Activity>(span.clone(), activity),
            Block::new::<state::StateMachine>(span.clone(), state),
            Block::new::<timing::Timing>(span, timing),
        ])
    }
}

fn without_locations(value: &Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.iter().map(without_locations).collect()),
        Value::Object(entries) => Value::Object(
            entries
                .iter()
                .filter(|(key, _)| {
                    !matches!(key.as_str(), "origin" | "time_origin" | "label_origin")
                })
                .map(|(key, value)| (key.clone(), without_locations(value)))
                .collect(),
        ),
        _ => value.clone(),
    }
}

#[test]
fn default_family_projections_match_independent_typed_models() {
    let mut app = app();
    app.register_frontend("independent", Independent);
    let inspect = |notation, source: SourceFile| {
        app.inspect_versioned(
            notation,
            &source,
            InspectionView::Model,
            InspectionVersion::V2,
        )
        .unwrap()
        .blocks
    };
    let expected = inspect(
        "independent",
        SourceFile::new("consumer.example", "independent model"),
    );
    for (reference, (kind, source)) in
        expected
            .iter()
            .zip([("activity", ACTIVITY), ("state", STATE), ("timing", TIMING)])
    {
        let blocks = inspect(NOTATION, SourceFile::new(format!("{kind}.puml"), source));
        for block in blocks {
            assert_eq!(block.block.family, reference.block.family);
            let actual = block.block.data.as_ref().unwrap();
            let reference = reference.block.data.as_ref().unwrap();
            assert_eq!(without_locations(actual), without_locations(reference));
            let inventory = match kind {
                "activity" => "nodes",
                "state" => "states",
                "timing" => "lifelines",
                _ => unreachable!(),
            };
            assert_eq!(
                actual[inventory][0]["origin"]["location"]["source_id"],
                format!("{kind}.puml")
            );
            assert_eq!(
                reference[inventory][0]["origin"]["location"]["source_id"],
                "consumer.example"
            );
        }
    }
}

#[test]
fn ambiguous_reference_text_and_keyword_aliases_keep_their_families() {
    let source = SourceFile::new(
        "ambiguous.puml",
        concat!(
            "@startuml\nparticipant A\nref over A\nstart\nend ref\nA -> A : hello\n--> \"A\"\n@enduml\n",
            "@startuml\nrobust \"First\" as state\nconcise \"Second\" as robust\n",
            "@0\nstate is as\nrobust is Waiting\nstate -> robust : request\n@enduml\n",
            "@startuml\nstate is {\nstate Child\n}\n@enduml\n",
        ),
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    let sequence = blocks[0].model::<sequence::Sequence>().unwrap();
    assert_eq!(sequence.participants[0].name, "A");
    assert!(sequence.events.iter().any(|event| matches!(
        &event.kind,
        sequence::EventKind::Message(message) if message.label.as_deref() == Some("hello")
    )));
    blocks[1].validate_strict().unwrap();
    let timing = blocks[1].model::<timing::Timing>().unwrap();
    assert_eq!(timing.events.len(), 3);
    assert_eq!(
        timing.events[0].kind,
        timing::EventKind::Change {
            lifeline: timing::LifelineId(0),
            state: "as".into()
        }
    );
    assert_eq!(
        timing.events[1].kind,
        timing::EventKind::Change {
            lifeline: timing::LifelineId(1),
            state: "Waiting".into()
        }
    );
    blocks[2].validate_strict().unwrap();
    let state = blocks[2].model::<state::StateMachine>().unwrap();
    let (parent, composite) = state.children(None).next().unwrap();
    assert_eq!(composite.name, "is");
    assert_eq!(state.children(Some(parent)).next().unwrap().1.name, "Child");
}

#[test]
fn repeated_legacy_activity_reuses_identity_and_mixed_syntax_is_partial() {
    let source = SourceFile::new(
        "legacy.puml",
        concat!(
            "@startuml\n(*) --> \"First\"\n--> \"Second\"\n--> \"First\"\n--> (*)\n@enduml\n",
            "@startuml\n(*) --> \"First\"\n:Other;\n--> (*)\n@enduml\n",
        ),
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let model = blocks[0].model::<Activity>().unwrap();
    assert_eq!(model.nodes.len(), 4);
    let edges: Vec<_> = model
        .flows
        .iter()
        .map(|edge| (edge.from.0, edge.to.0))
        .collect();
    assert_eq!(edges, [(0, 1), (1, 2), (2, 1), (1, 3)]);
    let returning = model.flows[2].origin.location();
    assert_eq!(source.slice(returning), Some("--> \"First\""));
    assert_ne!(returning, model.nodes[1].origin.location());
    let errors = blocks[1].validate_strict().unwrap_err();
    assert!(errors
        .iter()
        .any(|error| error.kind == DiagnosticKind::Syntax
            && source.slice(error.source.as_ref().unwrap()) == Some(":Other;")));
}

#[test]
fn a_cross_scope_implicit_state_reference_does_not_create_a_duplicate() {
    let source = SourceFile::new(
        "machine.puml",
        "@startuml\nstate Outer {\nstate Inner\nA --> Inner\n}\nA --> B\n@enduml",
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    let model = blocks[0].model::<state::StateMachine>().unwrap();
    assert_eq!(
        model
            .states
            .iter()
            .filter(|state| state.name == "A")
            .count(),
        1
    );
    assert_eq!(model.transitions.len(), 1);
    assert_eq!(
        source.slice(model.transitions[0].origin.location()),
        Some("A --> Inner")
    );
    assert!(blocks[0]
        .validate_strict()
        .unwrap_err()
        .iter()
        .any(|error| {
            error.kind == DiagnosticKind::Resolution
                && source.slice(error.source.as_ref().unwrap()) == Some("A --> B")
        }));
}

#[test]
fn activity_creole_preserves_multiline_and_guard_sources_without_graphics() {
    use diagrs::rich_text::{Inline, RichBlock};

    let source = SourceFile::new(
        "activity.puml",
        concat!(
            "@startuml\nstart\n:**Intake**:\nstop\n:value\n* Item\n** Nested;\n",
        "if (**Ready?**) then (//yes//)\n:Review;\nelse (//no//)\n:Wait;\nendif\nstop\n@enduml\n",
    ),
    );
    let block = app().analyze(NOTATION, &source).unwrap().remove(0);
    block.validate_strict().unwrap();
    let data = block.presentation::<activity::Presentation>().unwrap();
    let model = block.model::<Activity>().unwrap();
    assert_eq!(
        source.slice(&model.nodes[1].origin.authored),
        Some(":**Intake**:\nstop\n:value\n* Item\n** Nested;")
    );
    let label = &data.rich_nodes[&activity::NodeId(1)];
    assert!(label.plain_text().contains("stop"));
    assert!(label.plain_text().contains(":value"));
    let items = label
        .blocks
        .iter()
        .find_map(|block| {
            if let RichBlock::List(items) = &block.value {
                Some(items)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[1].depth, 1);
    assert_eq!(
        source.slice(items[1].content[0].origins[0].source.as_ref().unwrap()),
        Some("Nested")
    );
    for (index, word) in [(2, "yes"), (3, "no")] {
        assert_eq!(data.rich_flows[&index].plain_text(), word);
        let RichBlock::Paragraph(runs) = &data.rich_flows[&index].blocks[0].value else {
            panic!("Expected a guard paragraph");
        };
        assert!(matches!(runs[0].value, Inline::Styled { .. }));
        assert_eq!(
            source.slice(runs[0].origins[0].source.as_ref().unwrap()),
            Some(format!("//{word}//").as_str())
        );
    }
    let recovered = SourceFile::new(
        "recovery.puml",
        concat!(
            "@startuml\nstart\n:unclosed\n@enduml\n",
            "@startuml\nstart\n:**Later**;\nstop\n@enduml"
        ),
    );
    let blocks = app().analyze(NOTATION, &recovered).unwrap();
    assert_eq!(blocks[0].diagnostics().len(), 1);
    let block = &blocks[1];
    block.validate_strict().unwrap();
    let data = block.presentation::<activity::Presentation>().unwrap();
    assert_eq!(data.rich_nodes[&activity::NodeId(1)].plain_text(), "Later");
}

#[test]
fn activity_payloads_preserve_blank_lines_and_distinguish_repeated_runs() {
    let source = SourceFile::new(
        "activity.puml",
        concat!(
            "@startuml\nstart\n:Above\n\nBelow;\nstop\n@enduml\n",
            "@startuml\n(*) --> [**Same**] \"**Same**\"\n--> (*)\n@enduml",
        ),
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    let model = blocks[0].model::<Activity>().unwrap();
    assert_eq!(
        model.nodes[1].kind,
        activity::NodeKind::Action("Above\n\nBelow".into())
    );
    blocks[0].validate_strict().unwrap();
    blocks[1].validate_strict().unwrap();
    let data = blocks[1].presentation::<activity::Presentation>().unwrap();
    let span = |label: &diagrs::rich_text::RichDocument| {
        let diagrs::rich_text::RichBlock::Paragraph(runs) = &label.blocks[0].value else {
            panic!("Expected a paragraph");
        };
        runs[0].origins[0].source.as_ref().unwrap().bytes()
    };
    let expected: Vec<_> = source
        .text()
        .match_indices("**Same**")
        .map(|(start, _)| start..start + "**Same**".len())
        .collect();
    assert_eq!(span(&data.rich_flows[&0]), expected[0]);
    assert_eq!(span(&data.rich_nodes[&activity::NodeId(1)]), expected[1]);
}

#[test]
fn activity_multiline_scan_respects_component_actor_shorthand() {
    for suffix in [" as U", " #red", " <<Person>>"] {
        let source = SourceFile::new(
            "component.puml",
            format!("@startuml\ncomponent C\n:User:{suffix}\nC -> User : hello;\n@enduml\n"),
        );
        let block = app().analyze(NOTATION, &source).unwrap().remove(0);
        assert!(block.model::<structural::Structural>().is_some());
    }
}

#[test]
fn rich_activity_document_retains_source_without_an_image_grant() {
    use diagrs::{
        activity::{NodeId, Presentation},
        plantuml::{IncludeResolver, InputOptions, ResourceError, ResourceRequest},
        AnnotationKind, TextReferenceKind,
    };
    struct NoReads;
    impl IncludeResolver for NoReads {
        fn resolve_image(
            &self,
            _: ResourceRequest<'_>,
            _: usize,
        ) -> Result<Vec<u8>, ResourceError> {
            panic!("An ungranted Activity image reached the resolver");
        }
    }
    let source = SourceFile::new(
        "activity-annotations.puml",
        include_str!("../../rich-text/activity-annotations.puml"),
    );
    let blocks = PlantUml::with_options(NoReads, InputOptions::default())
        .analyze(&source)
        .unwrap();
    let data = blocks[0].presentation::<Presentation>().unwrap();
    let doc = &data.document;
    assert_eq!(doc.annotations[0].kind, AnnotationKind::Title);
    assert!(doc.annotations[1].targets.is_empty());
    assert!(doc.annotations[1].without_leader);
    assert!(doc.annotations[2].suppressed);
    assert_eq!(doc.annotations[3].targets, [NodeId(1)]);
    let model = blocks[0].model::<Activity>().unwrap();
    let [decision] = doc.annotations[6].targets.as_slice() else {
        panic!("Expected a note attached to the preceding conditional");
    };
    assert!(matches!(
        &model.nodes[decision.0].kind,
        activity::NodeKind::Decision(text) if text == "Documents ready?"
    ));
    assert_eq!(
        source.slice(&doc.annotations[6].origin.authored),
        Some("note right: **Conditional summary**")
    );
    assert!(doc.annotations[5].without_leader);
    assert_eq!(
        doc.annotations[3].style.fill.as_ref().unwrap().value,
        [173, 216, 230]
    );
    assert!(doc.annotations[3]
        .rich
        .as_ref()
        .unwrap()
        .plain_text()
        .contains("Guide"));
    assert!(doc.references.iter().any(|reference| {
        matches!(&reference.kind, TextReferenceKind::Link { target, .. } if target == "https://example.test/guide")
            && source.slice(reference.source.as_ref().unwrap()) == Some("[[https://example.test/guide Guide]]")
    }));
    assert_eq!(doc.annotations.last().unwrap().kind, AnnotationKind::Legend);
    assert!(doc.sprites[1].image.is_none());
    assert_eq!(blocks[0].diagnostics().len(), 2);
    assert!(blocks[0]
        .diagnostics()
        .iter()
        .all(|d| d.kind == DiagnosticKind::PolicyDenied));
    blocks[1].validate_strict().unwrap();
    let legacy = &blocks[1].presentation::<Presentation>().unwrap().document;
    assert_eq!(legacy.annotations[0].targets, [NodeId(0)]);
    assert!(!legacy.annotations[0].without_leader);
    assert_eq!(legacy.sprites.len(), 1);
    assert_eq!(doc.sprites[0].name, legacy.sprites[0].name);
    assert_ne!(doc.sprites[0].format, legacy.sprites[0].format);

    let application = app();
    let ast = application
        .inspect_versioned(
            NOTATION,
            &source,
            InspectionView::Ast,
            InspectionVersion::V2,
        )
        .unwrap();
    assert_eq!(ast.blocks.len(), 2);
    let modern = ast.blocks[0].block.data.as_ref().unwrap();
    assert_eq!(modern["diagram_kind"], "activity");
    let nodes = modern["nodes"].as_array().unwrap();
    assert!(nodes.iter().any(|node| {
        node["text"] == "note right: **Conditional summary**"
            && node["syntax"]["command"]["kind"] == "annotation"
            && node["origin"]["location"]["source_id"] == "activity-annotations.puml"
    }));
    let portable = application
        .inspect_versioned(
            NOTATION,
            &source,
            InspectionView::Model,
            InspectionVersion::V2,
        )
        .unwrap();
    assert_eq!(
        portable.blocks[0].block.data.as_ref().unwrap()["nodes"]
            .as_array()
            .unwrap()
            .len(),
        model.nodes.len()
    );
}
