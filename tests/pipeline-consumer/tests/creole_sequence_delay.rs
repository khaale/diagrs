use diagrs::{
    inspection::{
        InspectionVersion::{V1, V2},
        InspectionView, SCHEMA, SCHEMA_V2,
    },
    plantuml::{PlantUml, NOTATION},
    rich_text::{Inline, RichBlock},
    sequence::{Endpoint, EventId, EventKind, LineStyle, ParticipantId, Presentation, Sequence},
    Application, DiagnosticKind, Frontend, SourceFile,
};

const EXAMPLE: &str = include_str!("../../rich-text/delay-return.puml");

#[test]
fn delays_and_returns_keep_origins_and_ordered_model_facts() {
    let source = SourceFile::new("delay-return.puml", EXAMPLE);
    let blocks = PlantUml::default().analyze(&source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let presentation = block.presentation::<Presentation>().unwrap();
    assert_eq!(presentation.delays.len(), 3);
    let delay = &presentation.delays[0];
    assert_eq!(delay.position.before_event, 3);
    let label = delay.label.as_ref().unwrap();
    assert_eq!(label.plain_text(), "Some long delay\nWait");
    assert_eq!(
        source.slice(&delay.origin.authored),
        Some("... Some ~~long delay~~\\n<size:18>Wait</size> ..."),
    );
    let RichBlock::Paragraph(runs) = &label.blocks[0].value else {
        panic!("Expected a paragraph")
    };
    let waved = runs
        .iter()
        .find(|run| matches!(&run.value, Inline::Styled { style, .. } if style.wave.is_some()))
        .unwrap();
    assert_eq!(
        source.slice(waved.origins[0].source.as_ref().unwrap()),
        Some("~~long delay~~")
    );
    assert!(presentation.delays[2].label.is_none());

    let model = block.model::<Sequence>().unwrap();
    for (event, from, to, end_count, spell) in [
        (3, 2, 1, 0, "C --> B : explicit dashed"),
        (
            4,
            2,
            1,
            1,
            "return **worker** [[https://example.test/guide Guide]] <:innocent:>",
        ),
        (5, 1, 0, 1, "return //broker//"),
        (6, 0, 1, 0, "return plain response"),
    ] {
        let EventKind::Message(message) = &model.events[event].kind else {
            panic!("Expected message")
        };
        assert_eq!(message.source, Endpoint::Participant(ParticipantId(from)));
        assert_eq!(message.target, Endpoint::Participant(ParticipantId(to)));
        assert_eq!(message.line, LineStyle::Dashed);
        assert_eq!(message.changes.len(), end_count);
        assert_eq!(
            source.slice(&model.events[event].origin.authored),
            Some(spell)
        );
    }
    assert_eq!(model.activations[0].end, Some(EventId(5)));
    assert_eq!(model.activations[1].end, Some(EventId(4)));
    assert!(presentation.rich_events[&EventId(4)]
        .plain_text()
        .contains("worker Guide"));

    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    for (version, schema, kind) in [(V1, SCHEMA, "recovery"), (V2, SCHEMA_V2, "delay")] {
        let ast = app
            .inspect_versioned(NOTATION, &source, InspectionView::Ast, version)
            .unwrap();
        let value = serde_json::to_value(ast).unwrap();
        jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap())
            .unwrap()
            .validate(&value)
            .unwrap();
        let nodes = value["blocks"][0]["data"]["nodes"].as_array().unwrap();
        let node = nodes
            .iter()
            .find(|node| {
                node["text"]
                    .as_str()
                    .is_some_and(|text| text.starts_with("... Some"))
            })
            .unwrap();
        assert_eq!(node["syntax"]["kind"], kind);
        if version == V2 {
            assert_eq!(
                node["syntax"]["label"],
                "Some ~~long delay~~\\n<size:18>Wait</size>"
            );
            assert!(nodes.iter().any(|node| node["syntax"]["kind"] == "return"));
        }
    }
}

#[test]
fn callerless_return_and_activation_after_delay_recover() {
    let source = SourceFile::new(
        "recover.puml",
        concat!(
            "@startuml\nparticipant A\nreturn orphan\nA -> B : read\n...\nactivate B\n",
            "B --> A : later\n@enduml\n@startuml\nA -> B : sibling\n@enduml\n",
        ),
    );
    let blocks = PlantUml::default().analyze(&source).unwrap();
    assert_eq!(blocks.len(), 2);
    let diagnostics = blocks[0].diagnostics();
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Resolution);
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("return orphan")
    );
    assert_eq!(diagnostics[1].kind, DiagnosticKind::Syntax);
    assert_eq!(
        source.slice(diagnostics[1].source.as_ref().unwrap()),
        Some("activate B")
    );
    assert_eq!(blocks[0].model::<Sequence>().unwrap().events.len(), 2);
    blocks[1].validate_strict().unwrap();
}

#[test]
fn return_uses_active_calls_across_else_but_discards_the_message_fallback() {
    let source = SourceFile::new(
        "return-branches.puml",
        concat!(
            "@startuml\nalt first\nA -> B : call\nelse other\nreturn orphan\nend\n@enduml\n",
            "@startuml\nalt first\nA -> B ++ : call\nelse other\nreturn active\nend\n@enduml\n",
            "@startuml\nA -> B : call\nalt first\nreturn fallback\nend\n@enduml\n",
        ),
    );
    let blocks = PlantUml::default().analyze(&source).unwrap();
    assert_eq!(blocks.len(), 3);
    let diagnostic = &blocks[0].diagnostics()[0];
    assert_eq!(diagnostic.kind, DiagnosticKind::Resolution);
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("return orphan")
    );
    for (block, closes_activation) in blocks[1..].iter().zip([true, false]) {
        block.validate_strict().unwrap();
        let model = block.model::<Sequence>().unwrap();
        let EventKind::Message(returned) = &model.events.last().unwrap().kind else {
            panic!("Expected return message")
        };
        assert_eq!(returned.source, Endpoint::Participant(ParticipantId(1)));
        assert_eq!(returned.target, Endpoint::Participant(ParticipantId(0)));
        assert_eq!(returned.changes.len(), usize::from(closes_activation));
    }
}

#[test]
fn a_delay_requires_independent_sequence_family_evidence() {
    let source = SourceFile::new(
        "delay-context.puml",
        concat!(
            "@startuml\n... stand-alone ...\n@enduml\n",
            "@startuml\n...\n@enduml\n",
            "@startuml\n... introductory ...\nparticipant A\nA -> B : read\n@enduml\n",
        ),
    );
    let blocks = PlantUml::default().analyze(&source).unwrap();
    assert_eq!(blocks.len(), 3);
    assert!(blocks[..2]
        .iter()
        .all(|block| block.model::<Sequence>().is_none()));
    blocks[2].validate_strict().unwrap();
    assert_eq!(
        blocks[2]
            .presentation::<Presentation>()
            .unwrap()
            .delays
            .len(),
        1
    );
}

#[cfg(feature = "sequence-render")]
#[test]
fn placed_delay_fits_its_text_and_splits_activation_paint() {
    use diagrs::{
        graphics::{Font, Paint},
        sequence::presentation::{PlacedSequence, View},
        RenderOptions,
    };
    let source = SourceFile::new("delay-return.puml", EXAMPLE);
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    app.register_pipeline(diagrs::sequence_pipeline(font))
        .unwrap();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let prepared = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    let placement: &PlacedSequence = prepared.placement().unwrap();
    let view: &View = prepared.view().unwrap();
    assert_eq!(placement.delays.len(), 3);
    let (&id, bounds) = placement.delays.first_key_value().unwrap();
    assert!(source
        .slice(&view.delay_origin(id).unwrap().authored)
        .unwrap()
        .starts_with("... Some"));
    assert!(bounds.origin.x >= 0.0 && bounds.origin.x + bounds.size.width <= placement.size.width);
    assert!(bounds.origin.y > placement.event_rows[&view.event_id(EventId(1))]);
    assert!(
        bounds.origin.y + bounds.size.height < placement.event_rows[&view.event_id(EventId(3))]
    );
    let bars: Vec<_> = prepared
        .scene
        .items
        .iter()
        .filter_map(|item| {
            let id = item.occurrence?;
            if !placement.activations.contains_key(&id) {
                return None;
            }
            match item.paint {
                Paint::Box { bounds, .. } => Some(bounds),
                _ => None,
            }
        })
        .collect();
    assert!(bars.len() > placement.activations.len());
    for bar in bars {
        assert!(placement.delays.values().all(|gap| {
            bar.origin.y + bar.size.height <= gap.origin.y + 1e-9
                || bar.origin.y >= gap.origin.y + gap.size.height - 1e-9
        }));
    }
}

const COLORED_RETURNS: &str = include_str!("../../rich-text/colored-returns.puml");

#[test]
fn colored_returns_keep_call_origins_and_parallel_intent() {
    for teoz in [true, false] {
        let source = SourceFile::new(
            "colored-returns.puml",
            COLORED_RETURNS.replace("teoz true", &format!("teoz {teoz}")),
        );
        let block = PlantUml::default().analyze(&source).unwrap().remove(0);
        block.validate_strict().unwrap();
        let data = block.presentation::<Presentation>().unwrap();
        let model = block.model::<Sequence>().unwrap();
        assert_eq!(model.activations[0].end, Some(EventId(4)));
        assert_eq!(model.activations[1].end, Some(EventId(3)));
        for (event, from, to, ink, color_author) in [
            (3, 2, 1, [255, 0, 255], "& return #magenta"),
            (4, 1, 0, [0, 102, 204], "B <[#0066cc]-"),
            (5, 0, 1, [0, 102, 204], "B <[#0066cc]-"),
        ] {
            let EventKind::Message(message) = &model.events[event].kind else {
                panic!("Expected message")
            };
            assert_eq!(message.source, Endpoint::Participant(ParticipantId(from)));
            assert_eq!(message.target, Endpoint::Participant(ParticipantId(to)));
            assert_eq!(message.line, LineStyle::Dashed);
            let color = &data.message_strokes[&EventId(event)];
            assert_eq!(color.value, ink);
            assert!(source
                .slice(&color.origin.authored)
                .unwrap()
                .starts_with(color_author));
        }
        let label = &data.rich_events[&EventId(3)];
        let RichBlock::Paragraph(runs) = &label.blocks[0].value else {
            panic!("Expected paragraph");
        };
        assert_eq!(
            source.slice(runs[0].origins[0].source.as_ref().unwrap()),
            Some("**Reply**")
        );
        if teoz {
            assert_eq!(model.parallel_groups[0].events, [EventId(2), EventId(3)]);
        } else {
            assert!(model.parallel_groups.is_empty());
        }

        let mut app = Application::new();
        app.register_frontend(NOTATION, PlantUml::default());
        app.register_family::<Sequence>().unwrap();
        for (version, schema, kind) in [(V1, SCHEMA, "recovery"), (V2, SCHEMA_V2, "return")] {
            let ast = app
                .inspect_versioned(NOTATION, &source, InspectionView::Ast, version)
                .unwrap();
            let value = serde_json::to_value(ast).unwrap();
            jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap())
                .unwrap()
                .validate(&value)
                .unwrap();
            let node = value["blocks"][0]["data"]["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|node| node["text"].as_str().unwrap().starts_with("& return"))
                .unwrap();
            assert_eq!(node["syntax"]["kind"], kind);
            if version == V2 {
                assert_eq!(node["syntax"]["color"], "#magenta");
                assert_eq!(node["syntax"]["parallel"], true);
                assert_eq!(
                    node["syntax"]["label"],
                    "**Reply** [[https://example.test/guide Guide]]"
                );
            }
        }
    }
}

#[test]
fn an_invalid_return_color_does_not_close_the_active_call() {
    let source = SourceFile::new(
        "color-recovery.puml",
        concat!(
            "@startuml\nA -> B ++ : call\nreturn #unknown **ignored**\n",
            "return #abcdef **accepted**\n@enduml\n",
        ),
    );
    let block = PlantUml::default().analyze(&source).unwrap().remove(0);
    let diagnostics = block.diagnostics();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Unsupported);
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("return #unknown **ignored**")
    );
    let model = block.model::<Sequence>().unwrap();
    assert_eq!(model.events.len(), 2);
    assert_eq!(model.activations[0].end, Some(EventId(1)));
    let data = block.presentation::<Presentation>().unwrap();
    assert_eq!(data.rich_events[&EventId(1)].plain_text(), "accepted");
    assert_eq!(data.message_strokes[&EventId(1)].value, [171, 205, 239]);
}

#[test]
fn positioned_notes_and_delays_keep_parallel_returns_on_separate_rows() {
    for interruption in ["note over B : **Note**", "... //wait// ..."] {
        let text = format!(
            "@startuml\n!pragma teoz true\nA -> B ++ : call\n{interruption}\n&return #red **Ready**\n@enduml\n"
        );
        let source = SourceFile::new("return-after-row.puml", text);
        let block = PlantUml::default().analyze(&source).unwrap().remove(0);
        block.validate_strict().unwrap();
        let model = block.model::<Sequence>().unwrap();
        assert_eq!(model.activations[0].end, Some(EventId(1)));
        assert!(model.parallel_groups.is_empty());
        assert_eq!(
            block.presentation::<Presentation>().unwrap().rich_events[&EventId(1)].plain_text(),
            "Ready"
        );
    }
}
