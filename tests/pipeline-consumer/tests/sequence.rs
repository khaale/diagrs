use std::path::Path;

use diagrs::{
    plantuml::{
        ast::{sequence::Command, DiagramKind, NodeKind},
        Document, PlantUml, NOTATION,
    },
    sequence::{ActivationKind, Endpoint, EventKind, Model, Sequence, Side},
    structural::Structural,
    Application, Block, Completeness, DiagnosticKind, Family, SourceFile,
};
use serde_json::{json, Map, Value};

#[path = "../support/sequence_facts.rs"]
mod sequence_facts;
use sequence_facts::{activations, endpoint, messages, participants};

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
    let NodeKind::Sequence(Command::Activation {
        participant, kind, ..
    }) = &ast.nodes()[1].kind
    else {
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
fn nested_critical_groups_and_orphan_parallel_markers_keep_recovery_visible() {
    let (_, blocks) = analyze("@startuml\n!pragma teoz true\nalt one\n& A -> B : orphan\ncritical section\nalt internal\nInvented -> Ghost\nend\nend\nelse two\nB -> A\nend\n@enduml\n");
    let block = &blocks[0];
    assert_eq!(block.completeness(), Completeness::Partial);
    let model = block.model::<Sequence>().unwrap();
    assert_eq!(
        model
            .participants()
            .map(|(_, p)| p.name.as_str())
            .collect::<Vec<_>>(),
        ["A", "B", "Invented", "Ghost"]
    );
    assert!(model.parallel_groups.is_empty());
    let labels: Vec<_> = model
        .branches
        .iter()
        .skip(1)
        .map(|branch| branch.label.as_deref().unwrap())
        .collect();
    assert_eq!(labels, ["one", "section", "internal", "two"]);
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
fn note_contents_do_not_supply_family_evidence() {
    let (_, blocks) = analyze("@startuml\nhnote over A\ncomponent X\nend hnote\nA -> B\n@enduml\n");
    let block = &blocks[0];
    assert_eq!(block.family_key(), Some(Sequence::KEY));
    assert_eq!(block.completeness(), Completeness::Complete);
    let presentation = block
        .presentation::<diagrs::sequence::Presentation>()
        .unwrap();
    assert_eq!(presentation.document.annotations[0].text, "component X");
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

#[test]
fn public_ast_exposes_numbering_commands_as_typed_data() {
    use diagrs::plantuml::ast::sequence::NumberingCommand;

    let source = SourceFile::new(
        "numbers.puml",
        "@startuml\nautonumber 2.4.9 2 \"00\"\nA -> B\nautonumber stop\nautonumber resume 3\n@enduml\n",
    );
    let expanded = Document::scan(&source)
        .expand(0, &|_: &Path, _: &Path| None)
        .unwrap();
    let ast = expanded.parse();
    let commands: Vec<_> = ast
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Sequence(Command::Autonumber(command)) => Some(command),
            _ => None,
        })
        .collect();
    let [NumberingCommand::Start {
        counter,
        step,
        format,
    }, NumberingCommand::Stop, NumberingCommand::Resume {
        step: Some(3),
        format: None,
    }] = commands.as_slice()
    else {
        panic!("expected start, stop and resume");
    };
    assert_eq!(counter.text(), "2.4.9");
    assert_eq!(*step, Some(2));
    assert_eq!(format.as_ref().unwrap().pattern, "00");
}

#[test]
fn divider_tokens_preserve_raw_label_range_and_typed_event_order() {
    for (input, spelling, label) in [
        (
            include_str!("../fixtures/compatibility/sequence-input-gaps/divider.puml"),
            "== Dispatch stage ==",
            "Dispatch stage",
        ),
        (
            include_str!("../fixtures/compatibility/sequence-input-gaps/divider-triple.puml"),
            "=== Dispatch stage ===",
            "= Dispatch stage =",
        ),
    ] {
        let (source, blocks) = analyze(input);
        let model = strict_sequence(&blocks[0]);
        let expanded = Document::scan(&source)
            .expand(0, &|_: &Path, _: &Path| None)
            .unwrap();
        let ast = expanded.parse();
        let NodeKind::Sequence(Command::Divider {
            label: raw,
            label_span,
        }) = &ast.nodes()[3].kind
        else {
            panic!("expected divider syntax");
        };
        assert_eq!(raw, label);
        assert_eq!(expanded.text().slice(label_span), Some(label));
        let ordered: Vec<_> = model.events_in(Model::ROOT).collect();
        let [(_, before), (_, divider), (_, after)] = ordered.as_slice() else {
            panic!("expected two messages around the divider");
        };
        assert!(matches!(before.kind, EventKind::Message(_)));
        assert!(matches!(&divider.kind, EventKind::Divider { label: raw } if raw == label));
        assert!(matches!(after.kind, EventKind::Message(_)));
        assert_eq!(source.slice(divider.origin.location()), Some(spelling));
        assert_eq!(model.messages_in(Model::ROOT).count(), 2);
    }
}

#[test]
fn participant_redeclarations_keep_first_identity_and_move_display_membership() {
    let (source, blocks) = analyze(include_str!(
        "../fixtures/compatibility/sequence-input-gaps/redeclaration-membership.puml"
    ));
    let model = strict_sequence(&blocks[0]);
    let original = &model.participants[0];
    assert_eq!(original.name, "Original");
    assert_eq!(original.kind, diagrs::sequence::ParticipantKind::Actor);
    assert_eq!(original.alias.as_deref(), Some("A"));
    assert_eq!(
        source.slice(original.origin.location()),
        Some("actor \"Original\" as A")
    );
    assert_eq!(
        model
            .participants_in_display_order()
            .map(|(id, _)| id.0)
            .collect::<Vec<_>>(),
        [1, 2, 0],
    );
    let [first, second] = model.participant_boxes.as_slice() else {
        panic!("expected two boxes");
    };
    assert_eq!(first.members.iter().map(|id| id.0).collect::<Vec<_>>(), [1]);
    assert_eq!(
        second.members.iter().map(|id| id.0).collect::<Vec<_>>(),
        [2, 0]
    );
    let messages: Vec<_> = model.messages_in(Model::ROOT).collect();
    assert_eq!(messages[0].1.source, messages[1].1.target);
    assert_eq!(messages[1].1.target, messages[2].1.source);
    assert_eq!(model.activations[0].start, messages[0].0);
    assert_eq!(model.activations[0].end, Some(messages[1].0));
}

#[test]
fn box_closure_recovers_with_origins_and_leaves_valid_siblings_available() {
    let (source, blocks) = analyze(include_str!(
        "../fixtures/compatibility/sequence-input-gaps/box-recovery.puml"
    ));
    for (block, spelling) in blocks[..2].iter().zip(["endbox", "box \"Pending\""]) {
        let diagnostic = &block.diagnostics()[0];
        assert_eq!(diagnostic.kind, DiagnosticKind::Syntax);
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(spelling)
        );
        assert_eq!(
            block
                .model::<Sequence>()
                .unwrap()
                .messages_in(Model::ROOT)
                .count(),
            1
        );
    }
    strict_sequence(&blocks[2]);
}

#[test]
fn divider_and_box_require_a_participant_in_the_block() {
    for (body, spelling) in [("====", "===="), ("box Empty\nendbox", "box Empty")] {
        let input = format!("@startuml\n{body}\n@enduml\n");
        let (source, blocks) = analyze(&input);
        let [block] = blocks.as_slice() else {
            panic!("expected a recoverable sequence block")
        };
        let [diagnostic] = block.diagnostics() else {
            panic!("expected a diagnostic for the participant-free diagram")
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::Syntax);
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(spelling)
        );
        assert!(block.validate_strict().is_err());
    }
}

#[test]
fn divider_label_ending_in_bracket_keeps_its_own_rich_text_origin() {
    let (source, blocks) = analyze("@startuml\nA -> B\n== WAIT [ ==\n@enduml\n");
    let model = strict_sequence(&blocks[0]);
    let (divider, _) = model.events_in(Model::ROOT).nth(1).unwrap();
    let presentation = blocks[0]
        .presentation::<diagrs::sequence::Presentation>()
        .unwrap();
    let label = &presentation.rich_events[&divider];
    assert_eq!(label.plain_text(), "WAIT [");
    let origins = &label.blocks[0].origins;
    assert_eq!(origins.len(), 1);
    assert_eq!(
        source.slice(origins[0].source.as_ref().unwrap()),
        Some("WAIT [")
    );
    assert_eq!(
        source.slice(origins[0].origin.location()),
        Some("== WAIT [ ==")
    );
}
