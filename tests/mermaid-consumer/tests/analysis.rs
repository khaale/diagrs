use std::collections::HashMap;

use diagrs_core::{
    inspection::{BlockProjector, InspectionVersion},
    Completeness, DiagnosticKind, Family, Frontend, SourceFile,
};
use diagrs_mermaid::{
    ast::{Ast, Command},
    Mermaid, NOTATION,
};
use diagrs_sequence::{EventKind, Model, Sequence};

#[test]
fn independently_registered_frontend_exposes_typed_ast_and_sequence_model() {
    let source = SourceFile::new("message.mmd", include_str!("../fixtures/message.mmd"));
    let ast = Ast::parse(&source).unwrap();
    assert_eq!(source.slice(&ast.header), Some("sequenceDiagram"));
    let [node] = ast.nodes.as_slice() else {
        panic!("expected one message")
    };
    let Command::Message {
        from,
        arrow,
        to,
        label,
    } = &node.command
    else {
        panic!("expected a Mermaid message")
    };
    for (token, text) in [
        (from, "Client"),
        (arrow, "->>"),
        (to, "Billing"),
        (label, "pay"),
    ] {
        assert_eq!(token.text, text);
        assert_eq!(source.slice(&token.span), Some(text));
    }

    // The isolated application uses the core extension contracts directly.
    let frontend: Box<dyn Frontend> = Box::new(Mermaid);
    let frontends = HashMap::from([(NOTATION, frontend)]);
    let families = HashMap::from([(
        Sequence::KEY,
        BlockProjector::model::<Sequence>(Sequence::model_projector().unwrap()),
    )]);
    let (blocks, diagnostics) = frontends[NOTATION].inspect(&source, true);
    assert!(diagnostics.is_empty());
    let [block] = blocks.as_slice() else {
        panic!("expected one block")
    };
    assert!(block.validate_strict().is_ok());
    assert_eq!(block.syntax::<Ast>().unwrap().header, ast.header);
    let model = block.model::<Sequence>().unwrap();
    let participants: Vec<_> = model.participants().collect();
    assert_eq!(participants.len(), 2);
    for ((_, participant), name) in participants.iter().zip(["Client", "Billing"]) {
        assert!(participant.implicit);
        assert_eq!(participant.name, name);
        assert_eq!(source.slice(participant.origin.location()), Some(name));
    }
    let [(.., message, origin)] = model
        .messages_in(Model::ROOT)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!(message.source.participant(), Some(participants[0].0));
    assert_eq!(message.target.participant(), Some(participants[1].0));
    assert_eq!(message.label.as_deref(), Some("pay"));
    assert_eq!(
        source.slice(origin.location()),
        Some("Client->>Billing: pay")
    );

    let projection = &families[block.family_key().unwrap()];
    assert_eq!(
        projection.schema_id(InspectionVersion::V2),
        Some("urn:diagrs:sequence:1")
    );
    let data = projection
        .project(block, InspectionVersion::V2)
        .unwrap()
        .unwrap();
    assert_eq!(data["kind"], "sequence");
    assert_eq!(data["events"].as_array().unwrap().len(), 1);
}

#[test]
fn unsupported_group_remains_partial_without_leaking_events_into_alt_branches() {
    let source = SourceFile::new(
        "unsupported.mmd",
        include_str!("../fixtures/unsupported.mmd"),
    );
    let ast = Ast::parse(&source).unwrap();
    let recovery = ast
        .nodes
        .iter()
        .find(|node| matches!(node.command, Command::Recovery(_)))
        .unwrap();
    assert_eq!(source.slice(&recovery.span), Some("opt retry"));

    let blocks = Mermaid.analyze(&source).unwrap();
    let block = &blocks[0];
    assert_eq!(block.completeness(), Completeness::Partial);
    let [diagnostic] = block.validate_strict().unwrap_err() else {
        panic!("expected one diagnostic")
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("opt retry")
    );
    let model = block.model::<Sequence>().unwrap();
    assert_eq!(
        model
            .participants()
            .map(|(_, p)| p.name.as_str())
            .collect::<Vec<_>>(),
        ["Client", "Billing"]
    );
    let (_, fragment) = model.events_in(Model::ROOT).next().unwrap();
    let EventKind::Alternative(alternative) = &fragment.kind else {
        panic!("expected a recovered alternative")
    };
    assert_eq!(alternative.branches.len(), 2);
    for (&branch, label) in alternative.branches.iter().zip(["find", "unavailable"]) {
        let [message] = model
            .messages_in(branch)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        assert_eq!(message.1.label.as_deref(), Some(label));
    }
}

#[test]
fn malformed_fragment_boundaries_are_located() {
    let source = SourceFile::new(
        "invalid.mmd",
        "sequenceDiagram\n  else orphan\n  end\n  alt still open\n    A->>B: find\n",
    );
    let blocks = Mermaid.analyze(&source).unwrap();
    let diagnostics = blocks[0].validate_strict().unwrap_err();
    assert_eq!(
        diagnostics
            .iter()
            .map(|diagnostic| {
                assert_eq!(diagnostic.kind, DiagnosticKind::Syntax);
                source.slice(diagnostic.source.as_ref().unwrap()).unwrap()
            })
            .collect::<Vec<_>>(),
        ["else orphan", "end", "alt still open"]
    );
}

#[test]
fn standalone_header_is_required() {
    for input in [
        "",
        "flowchart LR\nA-->B",
        "```mermaid\nsequenceDiagram\n```",
    ] {
        let source = SourceFile::new("other.mmd", input);
        let diagnostic = Ast::parse(&source).unwrap_err();
        assert_eq!(diagnostic.kind, DiagnosticKind::Unrecognized);
        assert_eq!(diagnostic.source, Some(source.full_span()));
    }
}

#[test]
fn utf8_spans_and_recovery_keep_unsupported_arrow_endpoints_out_of_the_model() {
    let source = SourceFile::new(
        "crlf.mmd",
        "%% heading\r\nsequenceDiagram\r\n\tparticipant Б\r\n\tБ -->> А: готово\r\n\tБ -> Ghost: unsupported\r\n",
    );
    let ast = Ast::parse(&source).unwrap();
    let [declaration, message, unsupported] = ast.nodes.as_slice() else {
        panic!("expected a declaration, a message and a recovery node")
    };
    assert!(matches!(
        declaration.command,
        Command::Participant { label: None, .. }
    ));
    let Command::Message { arrow, label, .. } = &message.command else {
        panic!("expected a Mermaid message")
    };
    assert_eq!(source.slice(&arrow.span), Some("-->>"));
    assert_eq!(source.slice(&label.span), Some("готово"));
    assert!(matches!(unsupported.command, Command::Recovery(_)));
    assert_eq!(
        source.slice(&unsupported.span),
        Some("Б -> Ghost: unsupported")
    );

    let block = ast.analyze();
    assert_eq!(block.completeness(), Completeness::Partial);
    let model = block.model::<Sequence>().unwrap();
    let [(first_id, first), (second_id, second)] =
        model.participants().collect::<Vec<_>>().try_into().unwrap();
    assert_eq!((&*first.name, first.implicit), ("Б", false));
    assert_eq!((&*second.name, second.implicit), ("А", true));
    let [(_, message, _)] = model
        .messages_in(Model::ROOT)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!(message.source.participant(), Some(first_id));
    assert_eq!(message.target.participant(), Some(second_id));
}

#[test]
fn unsupported_branch_label_keeps_its_messages_separate() {
    for label in ["try<br/>again", "retry #59; later"] {
        let source = SourceFile::new(
            "labels.mmd",
            format!(
                "sequenceDiagram\nalt found\n  A->>B: return\nELSE {label}\n  B->>A: retry\nEND\n"
            ),
        );
        let blocks = Mermaid.analyze(&source).unwrap();
        let block = &blocks[0];
        let [diagnostic] = block.validate_strict().unwrap_err() else {
            panic!("expected one diagnostic")
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(label)
        );
        let model = block.model::<Sequence>().unwrap();
        let (_, fragment) = model.events_in(Model::ROOT).next().unwrap();
        let EventKind::Alternative(alternative) = &fragment.kind else {
            panic!("expected a recovered alternative")
        };
        let [first, second] = alternative.branches.as_slice() else {
            panic!("expected two branches")
        };
        assert_eq!(model.messages_in(*first).count(), 1);
        let [(_, message, _)] = model
            .messages_in(*second)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        assert_eq!(message.label.as_deref(), Some("retry"));
    }
}
