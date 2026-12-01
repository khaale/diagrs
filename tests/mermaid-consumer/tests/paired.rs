#![cfg(feature = "compose")]

use std::path::Path;

use diagrs::{
    inspection::{InspectionVersion, InspectionView, ProjectionOutcome},
    plantuml::{
        self,
        ast::{sequence::Command as PlantCommand, NodeKind},
        Document, PlantUml,
    },
    sequence::{BranchId, EventKind, LineStyle, Model, ParticipantId, Sequence},
    Application, Block, SourceFile,
};
use diagrs_mermaid::{
    ast::{Ast, Command},
    Mermaid,
};
use serde_json::{json, Value};

const PAIRS: [[(&str, &str, &str); 2]; 2] = [
    [
        (
            diagrs_mermaid::NOTATION,
            "message.mmd",
            include_str!("../fixtures/message.mmd"),
        ),
        (
            plantuml::NOTATION,
            "message.puml",
            include_str!("../fixtures/message.puml"),
        ),
    ],
    [
        (
            diagrs_mermaid::NOTATION,
            "alternatives.mmd",
            include_str!("../fixtures/alternatives.mmd"),
        ),
        (
            plantuml::NOTATION,
            "alternatives.puml",
            include_str!("../fixtures/alternatives.puml"),
        ),
    ],
];

fn application() -> Application {
    let mut app = Application::new();
    app.register_frontend(diagrs_mermaid::NOTATION, Mermaid);
    app.register_frontend(plantuml::NOTATION, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    app
}

fn analyze(app: &Application, notation: &str, source: &SourceFile) -> Block {
    let [block] = app
        .analyze(notation, source)
        .unwrap()
        .try_into()
        .ok()
        .unwrap();
    assert!(block.validate_strict().is_ok(), "{:?}", block.diagnostics());
    block
}

fn key(model: &Model, id: ParticipantId) -> &str {
    let participant = model.participant(id).unwrap();
    participant.alias.as_deref().unwrap_or(&participant.name)
}

fn messages(model: &Model, branch: BranchId, source: &SourceFile, commands: &[&str]) -> Value {
    let messages: Vec<_> = model.messages_in(branch).collect();
    assert_eq!(messages.len(), commands.len());
    messages
        .into_iter()
        .zip(commands)
        .map(|((_, msg, origin), command)| {
            assert_eq!(source.slice(origin.location()), Some(*command));
            json!([
                key(model, msg.source.participant().unwrap()),
                key(model, msg.target.participant().unwrap()),
                msg.label,
                msg.line == LineStyle::Dashed,
            ])
        })
        .collect()
}

fn projected(app: &Application, notation: &str, source: &SourceFile) -> Value {
    let result = app
        .inspect_versioned(
            notation,
            source,
            InspectionView::Model,
            InspectionVersion::V2,
        )
        .unwrap();
    assert!(result.diagnostics.is_empty());
    let [block] = result.blocks.as_slice() else {
        panic!("expected one projected block")
    };
    assert_eq!(block.block.completeness, "complete");
    assert!(
        matches!(&block.projection, Some(ProjectionOutcome::Available { schema_id }) if schema_id == "urn:diagrs:sequence:1")
    );
    block.block.data.clone().unwrap()
}

#[test]
fn paired_message_has_equivalent_semantics_and_its_own_arrow_span() {
    let app = application();
    for (notation, path, input) in PAIRS[0] {
        let source = SourceFile::new(path, input);
        let command = if notation == diagrs_mermaid::NOTATION {
            let ast = Ast::parse(&source).unwrap();
            let Command::Message { arrow, .. } = &ast.nodes[0].command else {
                panic!("expected a Mermaid message")
            };
            assert_eq!(source.slice(&arrow.span), Some("->>"));
            "Client->>Billing: pay"
        } else {
            let expanded = Document::scan(&source)
                .expand(0, &|_: &Path, _: &Path| None)
                .unwrap();
            let ast = expanded.parse();
            let NodeKind::Sequence(PlantCommand::Message(message)) = &ast.nodes()[0].kind else {
                panic!("expected a PlantUML message")
            };
            assert_eq!(expanded.text().slice(&message.arrow_span), Some("->"));
            let origin = expanded.origin(&message.arrow_span).unwrap();
            let line = source.slice(origin.location()).unwrap();
            let start = origin.location().bytes().start + line.find("->").unwrap();
            assert_eq!(
                source.slice(&source.span(start..start + 2).unwrap()),
                Some("->")
            );
            "Client -> Billing : pay"
        };
        let block = analyze(&app, notation, &source);
        let model = block.model::<Sequence>().unwrap();
        assert_eq!(
            model
                .participants()
                .map(|(_, p)| (p.name.as_str(), p.implicit))
                .collect::<Vec<_>>(),
            [("Client", true), ("Billing", true)]
        );
        assert_eq!(
            messages(model, Model::ROOT, &source, &[command]),
            json!([["Client", "Billing", "pay", false]])
        );
    }
}

#[test]
fn paired_alternatives_share_catalog_and_ordered_branch_facts_through_registered_projection() {
    let app = application();
    for (notation, path, input) in PAIRS[1] {
        let source = SourceFile::new(path, input);
        let block = analyze(&app, notation, &source);
        let model = block.model::<Sequence>().unwrap();
        let mermaid = notation == diagrs_mermaid::NOTATION;
        let declarations = if mermaid {
            ["participant C as Client", "participant B as Billing API"]
        } else {
            [
                "participant \"Client\" as C",
                "participant \"Billing API\" as B",
            ]
        };
        let catalog: Vec<_> = model
            .participants()
            .zip(declarations)
            .map(|((id, p), declaration)| {
                assert_eq!(source.slice(p.origin.location()), Some(declaration));
                (key(model, id), p.name.as_str(), p.implicit)
            })
            .collect();
        assert_eq!(model.participants().count(), 2);
        assert_eq!(
            catalog,
            [("C", "Client", false), ("B", "Billing API", false)]
        );

        let [(_, event)] = model
            .events_in(Model::ROOT)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let EventKind::Alternative(alternative) = &event.kind else {
            panic!("expected an alternative")
        };
        let [first, second] = alternative.branches.as_slice() else {
            panic!("expected two branches")
        };
        for (&id, (label, line)) in [first, second]
            .into_iter()
            .zip([("найдено", "alt найдено"), ("пусто", "else пусто")])
        {
            let branch = model.branch(id).unwrap();
            assert_eq!(branch.label.as_deref(), Some(label));
            assert_eq!(
                source.slice(branch.origin.as_ref().unwrap().location()),
                Some(line)
            );
        }
        assert_eq!(
            source.slice(alternative.end.as_ref().unwrap().location()),
            Some("end")
        );
        let (first_commands, second_command) = if mermaid {
            (["C->>B: find", "B-->>C: found"], "C->>B: create")
        } else {
            (["C -> B : find", "B --> C : found"], "C -> B : create")
        };
        assert_eq!(
            messages(model, *first, &source, &first_commands),
            json!([["C", "B", "find", false], ["B", "C", "found", true]])
        );
        assert_eq!(
            messages(model, *second, &source, &[second_command]),
            json!([["C", "B", "create", false]])
        );

        let data = projected(&app, notation, &source);
        assert_eq!(data["participants"][1]["name"], "Billing API");
        assert_eq!(data["participants"][1]["alias"], "B");
        assert_eq!(data["branches"][first.0]["label"], "найдено");
        assert_eq!(data["branches"][second.0]["label"], "пусто");
        let facts = data["events"].as_array().unwrap();
        for (fact, line) in facts[1..]
            .iter()
            .zip(first_commands.into_iter().chain([second_command]))
        {
            let location = &fact["origin"]["location"];
            let start = location["start"].as_u64().unwrap() as usize;
            let end = location["end"].as_u64().unwrap() as usize;
            assert_eq!(location["source_id"], path);
            assert_eq!(&source.text()[start..end], line);
        }
        assert_eq!(facts.len(), 4);
    }
}

#[cfg(feature = "render")]
#[test]
fn paired_views_use_the_same_engine_and_svg_exporter() {
    use diagrs::{
        graphics::{ExportOptions, Font},
        sequence::presentation::{ModelObject, PlacedSequence, View},
        sequence_pipeline,
        svg::Svg,
        RenderOptions,
    };

    let mut app = application();
    let font = Font::new(
        include_bytes!("../../pipeline-consumer/fixtures/m3/font/GolosText.ttf").as_slice(),
    )
    .unwrap();
    app.register_pipeline(sequence_pipeline(font)).unwrap();
    app.register_exporter("svg", Svg);
    for (pair, labels) in PAIRS.into_iter().zip([
        &["Client", "Billing", "pay"][..],
        &[
            "Client",
            "Billing API",
            "alt",
            "[найдено]",
            "[пусто]",
            "find",
            "found",
            "create",
        ][..],
    ]) {
        for (notation, path, input) in pair {
            let source = SourceFile::new(path, input);
            let block = analyze(&app, notation, &source);
            let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
            assert_eq!(prepared.engine, "sequence");
            assert!(prepared.warnings.is_empty());
            let view = prepared.view::<View>().unwrap();
            let placement = prepared.placement::<PlacedSequence>().unwrap();
            assert_eq!(placement.participants.len(), 2);
            let model = block.model::<Sequence>().unwrap();
            for (id, participant) in model.participants() {
                let (object, origin) = view.association(view.participant_id(id)).unwrap();
                assert_eq!(object, ModelObject::Participant(id));
                assert_eq!(origin, &participant.origin);
                assert_eq!(view.model().participant(id).unwrap().name, participant.name);
            }
            for (branch, _) in model.branches.iter().enumerate() {
                let branch = BranchId(branch);
                let mut previous_row = None;
                for (id, message, origin) in model.messages_in(branch) {
                    let occurrence = view.event_id(id);
                    assert_eq!(
                        view.association(occurrence),
                        Some((ModelObject::Event(id), origin))
                    );
                    let placed = &placement.messages[&occurrence];
                    let [from, to] = placed.route.as_slice() else {
                        panic!("expected a straight inter-participant route")
                    };
                    let column =
                        |id| placement.participants[&view.participant_id(id)].lifeline[0].x;
                    assert_eq!(from.x, column(message.source.participant().unwrap()));
                    assert_eq!(to.x, column(message.target.participant().unwrap()));
                    assert_eq!(from.y, to.y);
                    assert!(previous_row.is_none_or(|row| row < from.y));
                    if branch != Model::ROOT {
                        let bounds = placement.branches[&view.branch_id(branch)].bounds;
                        assert!(
                            from.y > bounds.origin.y
                                && from.y < bounds.origin.y + bounds.size.height
                        );
                    }
                    previous_row = Some(from.y);
                }
            }

            let svg = app
                .export(&prepared.scene, "svg", &ExportOptions::default())
                .unwrap();
            assert_eq!(svg.media_type, "image/svg+xml");
            let xml = roxmltree::Document::parse(std::str::from_utf8(&svg.bytes).unwrap()).unwrap();
            assert_eq!(xml.root_element().tag_name().name(), "svg");
            let text: Vec<_> = xml
                .descendants()
                .filter(|node| node.is_text())
                .filter_map(|node| node.text())
                .collect();
            for label in labels {
                assert!(text.contains(label), "missing {label} in {path} SVG");
            }
        }
    }
}
