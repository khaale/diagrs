use std::path::Path;

use diagrs::{
    plantuml::{
        ast::{sequence::Command, DiagramKind, NodeKind},
        Document, PlantUml, NOTATION,
    },
    sequence::{
        ActivationKind, BranchId, Endpoint, EventKind, Model, ParticipantId, Sequence, Side,
    },
    structural::Structural,
    Application, Block, Completeness, DiagnosticKind, Family, SourceFile,
};
use serde_json::{json, Map, Value};

macro_rules! fixture {
    ($case:literal) => {
        (
            include_str!(concat!(
                "../../plantuml-baseline/cases/",
                $case,
                "/input.puml"
            )),
            include_str!(concat!(
                "../../plantuml-baseline/cases/",
                $case,
                "/expected.json"
            )),
        )
    };
}

fn application() -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_family::<Structural>().unwrap();
    app.register_family::<Sequence>().unwrap();
    app
}

fn analyze(text: &str) -> (SourceFile, Vec<Block>) {
    let source = SourceFile::new("sequence.puml", text);
    let blocks = application().analyze(NOTATION, &source).unwrap();
    (source, blocks)
}

fn strict_sequence(block: &Block) -> &Model {
    assert_eq!(block.family_key(), Some(Sequence::KEY));
    assert!(block.validate_strict().is_ok(), "{:?}", block.diagnostics());
    block.model::<Sequence>().unwrap()
}

fn key(model: &Model, id: ParticipantId) -> &str {
    let participant = model.participant(id).unwrap();
    participant.alias.as_deref().unwrap_or(&participant.name)
}

fn endpoint(model: &Model, endpoint: Endpoint) -> &str {
    match endpoint {
        Endpoint::Participant(id) => key(model, id),
        Endpoint::External(Side::Left) => "external:left",
        Endpoint::External(Side::Right) => "external:right",
    }
}

fn participants(model: &Model) -> Value {
    Value::Object(
        model
            .participants()
            .map(|(id, participant)| {
                (
                    key(model, id).to_owned(),
                    json!({ "name": participant.name }),
                )
            })
            .collect(),
    )
}

fn messages(model: &Model, branch: BranchId) -> Value {
    Value::Array(
        model
            .messages_in(branch)
            .map(|(_, message, _)| {
                let mut fact = json!({
                    "source": endpoint(model, message.source),
                    "target": endpoint(model, message.target),
                    "label": message.label,
                });
                for change in &message.changes {
                    let field = match change.kind {
                        ActivationKind::Start => "activates",
                        ActivationKind::End => "deactivates",
                    };
                    fact[field] = json!(key(model, change.participant));
                }
                fact
            })
            .collect(),
    )
}

fn activations(model: &Model) -> Value {
    Value::Array(
        model
            .activations
            .iter()
            .map(|activation| {
                json!({
                    "participant": key(model, activation.participant),
                    "start": activation.start.0,
                    "end": activation.end.map(|id| id.0),
                    "depth": activation.depth,
                })
            })
            .collect(),
    )
}

fn expected(text: &str, block: usize) -> Value {
    serde_json::from_str::<Value>(text).unwrap()["blocks"][block]["facts"]["model"].clone()
}

#[test]
fn message_only_block_exposes_source_arrow_and_implicit_participants() {
    let (text, facts) = fixture!("sequence-message");
    let (source, blocks) = analyze(text);
    let expanded = Document::scan(&source)
        .expand(0, &|_: &Path, _: &Path| None)
        .unwrap();
    let ast = expanded.parse();
    assert_eq!(ast.diagram_kind(), DiagramKind::Sequence);
    let [node] = ast.nodes() else {
        panic!("expected one command")
    };
    let NodeKind::Sequence(Command::Message(message)) = &node.kind else {
        panic!("expected a message")
    };
    assert_eq!(message.arrow, "->");
    assert_eq!(expanded.text().slice(&message.arrow_span), Some("->"));
    let origin = expanded.origin(&message.arrow_span).unwrap();
    assert_eq!(
        source.slice(origin.location()),
        Some("Client -> Billing : pay")
    );
    assert_eq!(source.slice(blocks[0].source()), Some(text.trim_end()));

    let model = strict_sequence(&blocks[0]);
    assert!(model
        .participants()
        .all(|(_, participant)| participant.implicit));
    assert_eq!(
        json!({
            "participants": participants(model), "messages": messages(model, Model::ROOT)
        }),
        expected(facts, 0)
    );
}

#[test]
fn alternative_queries_preserve_branch_order_identity_and_utf8_origins() {
    let (text, facts) = fixture!("sequence-branches");
    let (source, blocks) = analyze(text);
    let expanded = Document::scan(&source)
        .expand(0, &|_: &Path, _: &Path| None)
        .unwrap();
    let ast = expanded.parse();
    assert!(matches!(
        ast.nodes()[0].kind,
        NodeKind::Sequence(Command::Participant(_))
    ));
    assert!(matches!(
        ast.nodes()[2].kind,
        NodeKind::Sequence(Command::Alt(_))
    ));
    assert!(matches!(
        ast.nodes()[5].kind,
        NodeKind::Sequence(Command::Else(_))
    ));
    assert!(matches!(
        ast.nodes()[7].kind,
        NodeKind::Sequence(Command::End)
    ));

    let model = strict_sequence(&blocks[0]);
    let [(_, fragment)] = model
        .events_in(Model::ROOT)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let EventKind::Alternative(alternative) = &fragment.kind else {
        panic!("expected an alternative")
    };
    let [first, second] = alternative.branches.as_slice() else {
        panic!("expected two branches")
    };
    assert_eq!(
        source.slice(fragment.origin.location()),
        Some("alt есть заказ")
    );
    assert_eq!(
        source.slice(alternative.end.as_ref().unwrap().location()),
        Some("end")
    );
    assert_eq!(
        source.slice(
            model
                .branch(*second)
                .unwrap()
                .origin
                .as_ref()
                .unwrap()
                .location()
        ),
        Some("else пусто")
    );
    let first_branch: Vec<_> = model.messages_in(*first).collect();
    let second_branch: Vec<_> = model.messages_in(*second).collect();
    assert_eq!(first_branch[0].1.source, second_branch[0].1.source);
    assert_eq!(first_branch[0].1.target, first_branch[1].1.source);
    assert_eq!(
        first_branch
            .iter()
            .chain(&second_branch)
            .map(|(_, _, origin)| { source.slice(origin.location()).unwrap() })
            .collect::<Vec<_>>(),
        [
            "C -> S ++ : найти",
            "S --> C -- : найден",
            "C -> C : создать"
        ]
    );
    let branches: Map<String, Value> = alternative
        .branches
        .iter()
        .map(|&id| {
            (
                model.branch(id).unwrap().label.clone().unwrap(),
                json!({ "messages": messages(model, id) }),
            )
        })
        .collect();
    assert_eq!(
        json!({ "participants": participants(model), "branches": branches }),
        expected(facts, 0)
    );
    assert_eq!(
        activations(model),
        json!([{ "participant": "S", "start": 1, "end": 2, "depth": 0 }])
    );
}

#[test]
fn external_arrows_do_not_create_participants_and_lifetimes_nest() {
    let (text, facts) = fixture!("sequence-external");
    let (source, blocks) = analyze(text);
    let expanded = Document::scan(&source)
        .expand(0, &|_: &Path, _: &Path| None)
        .unwrap();
    let ast = expanded.parse();
    let arrows: Vec<_> = ast
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Sequence(Command::Message(message)) => Some(message.arrow.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(arrows, ["[->", "->", "-->", "-->]", "[<-", "<-]"]);
    let NodeKind::Sequence(Command::Activation { participant, kind }) = &ast.nodes()[1].kind else {
        panic!("expected a standalone activation")
    };
    assert_eq!(
        (participant.as_str(), *kind),
        ("Gateway", ActivationKind::Start)
    );
    let model = strict_sequence(&blocks[0]);
    assert_eq!(
        json!({
            "participants": participants(model), "messages": messages(model, Model::ROOT),
            "activations": activations(model),
        }),
        expected(facts, 0)
    );
}

#[test]
fn teoz_upstream_groups_and_inline_lifetimes_match_reviewed_facts() {
    for (text, facts) in [
        fixture!("sequence-teoz-0006"),
        fixture!("sequence-teoz-0008"),
    ] {
        let (source, blocks) = analyze(text);
        let expanded = Document::scan(&source)
            .expand(0, &|_: &Path, _: &Path| None)
            .unwrap();
        let ast = expanded.parse();
        let directive = &ast.nodes()[0];
        assert!(matches!(
            directive.kind,
            NodeKind::Sequence(Command::Teoz(true))
        ));
        let origin = expanded.origin(&directive.span).unwrap();
        assert_eq!(source.slice(origin.location()), Some("!pragma teoz true"));
        let markers: Vec<_> = ast
            .nodes()
            .iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Sequence(Command::Message(message)) => message.parallel_marker.as_ref(),
                _ => None,
            })
            .collect();
        assert_eq!(markers.len(), 4);
        for span in markers {
            assert_eq!(expanded.text().slice(span), Some("&"));
            assert!(source
                .slice(expanded.origin(span).unwrap().location())
                .unwrap()
                .starts_with("& "));
        }

        let model = strict_sequence(&blocks[0]);
        let groups: Vec<Vec<_>> = model
            .parallel_groups
            .iter()
            .enumerate()
            .map(|(index, group)| {
                assert_eq!(group.branch, Model::ROOT);
                group
                    .events
                    .iter()
                    .map(|id| {
                        let EventKind::Message(message) = &model.event(*id).unwrap().kind else {
                            panic!("expected a message")
                        };
                        assert_eq!(message.parallel.unwrap().0, index);
                        id.0
                    })
                    .collect()
            })
            .collect();
        assert_eq!(
            json!({
                "participants": participants(model), "messages": messages(model, Model::ROOT),
                "activations": activations(model), "parallel_groups": groups,
            }),
            expected(facts, 0)
        );
    }
}

#[test]
fn facade_queries_two_families_with_block_scoped_aliases() {
    let (text, facts) = fixture!("mixed-component-sequence");
    let (source, blocks) = analyze(text);
    let [component, sequence] = blocks.as_slice() else {
        panic!("expected two blocks")
    };
    assert_eq!(component.family_key(), Some(Structural::KEY));
    assert_eq!(component.completeness(), Completeness::Complete);
    assert!(component.diagnostics().is_empty());
    assert!(sequence.diagnostics().is_empty());
    assert_ne!(component.source(), sequence.source());
    assert!(component.model::<Sequence>().is_none());
    assert!(sequence.model::<Structural>().is_none());
    let structural = component.model::<Structural>().unwrap();
    let relation = &structural.relations()[0];
    let element = structural.element(relation.from).unwrap();
    assert_eq!(
        structural.element(relation.to).unwrap().alias.as_deref(),
        Some("Store")
    );
    assert_eq!(
        json!({ "component": element.name, "alias": element.alias }),
        expected(facts, 0)
    );
    assert_eq!(
        source.slice(element.origin.location()),
        Some("component \"Catalog\" as Shared")
    );
    let model = strict_sequence(sequence);
    let (_, first, _) = model.messages_in(Model::ROOT).next().unwrap();
    let caller = model
        .participant(first.source.participant().unwrap())
        .unwrap();
    assert_eq!(
        source.slice(caller.origin.location()),
        Some("participant \"Caller\" as Shared")
    );
    assert_eq!(
        json!({
            "participants": participants(model), "messages": messages(model, Model::ROOT)
        }),
        expected(facts, 1)
    );
}

#[test]
fn invalid_command_is_recovered_without_contaminating_sibling_blocks() {
    let (invalid, _) = fixture!("invalid-sequence");
    let (component_and_sequence, _) = fixture!("mixed-component-sequence");
    let (source, blocks) = analyze(&format!("{invalid}{component_and_sequence}"));
    let [invalid, component, sequence] = blocks.as_slice() else {
        panic!("expected three blocks")
    };
    assert_eq!(invalid.family_key(), Some(Sequence::KEY));
    assert_eq!(invalid.model::<Sequence>().unwrap().participants.len(), 1);
    let diagnostics = invalid.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Unrecognized);
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("this is deliberately invalid plantuml !?!")
    );
    assert!(component.validate_strict().is_ok());
    strict_sequence(sequence);
}

#[test]
fn unsupported_groups_and_orphan_parallel_markers_keep_recovery_visible() {
    let (_, blocks) = analyze("@startuml\n!pragma teoz true\nalt one\n& A -> B : orphan\nloop repeated\nalt internal\nInvented -> Ghost\nend\nend\nelse two\nB -> A\nend\n@enduml\n");
    let block = &blocks[0];
    assert_eq!(block.completeness(), Completeness::Partial);
    let model = block.model::<Sequence>().unwrap();
    assert_eq!(
        model
            .participants()
            .map(|(_, p)| p.name.as_str())
            .collect::<Vec<_>>(),
        ["A", "B"]
    );
    assert!(model.parallel_groups.is_empty());
    let mut branches = model.branches.iter().skip(1);
    assert_eq!(branches.next().unwrap().label.as_deref(), Some("one"));
    assert_eq!(branches.next().unwrap().label.as_deref(), Some("two"));
}

#[test]
fn initial_deactivation_requires_an_active_participant() {
    let (source, blocks) = analyze("@startuml\nactivate Active\ndeactivate Other\n@enduml\n");
    let block = &blocks[0];
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Syntax);
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("deactivate Other")
    );
    assert_eq!(block.model::<Sequence>().unwrap().activations.len(), 1);
}

#[test]
fn bracketed_message_label_does_not_turn_an_external_arrow_into_a_component() {
    let (_, blocks) =
        analyze("@startuml\n[-> Gateway : status [ok]\n@enduml\n@startuml\n[-> weird]\n@enduml\n");
    let model = strict_sequence(&blocks[0]);
    let (_, message, _) = model.messages_in(Model::ROOT).next().unwrap();
    assert_eq!(message.source, Endpoint::External(Side::Left));
    assert_eq!(message.label.as_deref(), Some("status [ok]"));
    assert_eq!(
        blocks[1].model::<Structural>().unwrap().elements()[0].name,
        "-> weird"
    );
}

#[test]
fn unsupported_note_contents_do_not_supply_family_evidence() {
    let (_, blocks) = analyze("@startuml\nhnote over A\ncomponent X\nend hnote\nA -> B\n@enduml\n");
    let block = &blocks[0];
    assert_eq!(block.family_key(), Some(Sequence::KEY));
    assert_eq!(block.completeness(), Completeness::Partial);
    let model = block.model::<Sequence>().unwrap();
    assert_eq!(
        model
            .participants()
            .map(|(_, p)| p.name.as_str())
            .collect::<Vec<_>>(),
        ["A", "B"]
    );
}

#[test]
fn doubly_quoted_participant_alias_is_diagnosed() {
    let (source, blocks) = analyze("@startuml\nparticipant \"one\" as \"two\"\n@enduml\n");
    let block = &blocks[0];
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Syntax);
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("participant \"one\" as \"two\"")
    );
}

#[test]
fn command_keywords_can_be_message_endpoints() {
    let (_, blocks) =
        analyze("@startuml\nparticipant A\nalt -> B\nloop -> A\nnote -> B\ncomponent -> B\n@enduml\n@startuml\npackage -> B\n@enduml\n");
    let model = strict_sequence(&blocks[0]);
    let senders: Vec<_> = model
        .messages_in(Model::ROOT)
        .map(|(_, message, _)| endpoint(model, message.source))
        .collect();
    assert_eq!(senders, ["alt", "loop", "note", "component"]);
    let model = strict_sequence(&blocks[1]);
    let (_, message, _) = model.messages_in(Model::ROOT).next().unwrap();
    assert_eq!(endpoint(model, message.source), "package");
}

#[test]
fn same_message_reactivation_is_an_error_and_opens_no_interval() {
    let (source, blocks) = analyze("@startuml\nA -> B\ndeactivate B\nactivate B\n@enduml\n");
    let block = &blocks[0];
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Syntax);
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("activate B")
    );
    let model = block.model::<Sequence>().unwrap();
    assert!(model.activations.is_empty());
    assert_eq!(model.events_in(Model::ROOT).count(), 2);
}
