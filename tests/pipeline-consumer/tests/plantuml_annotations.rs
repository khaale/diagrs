#![cfg(all(
    feature = "render",
    feature = "sequence-render",
    feature = "uml-render",
    feature = "activity-render"
))]

use diagrs::{
    activity::{Activity, NodeId, Presentation as ActivityPresentation},
    graphics::{Color, Item, Paint, PathCommand, Point, Rect, Size},
    plantuml::{PlantUml, NOTATION},
    rich_text::RichBlock,
    sequence::{presentation::PlacedSequence, ParticipantId, Presentation, Sequence},
    structural::{
        presentation::uml::{ClassObject, Diagram},
        uml::class::Class,
    },
    svg::Svg,
    timing::{Presentation as TimingPresentation, Time, Timing},
    Application, Block, DiagnosticKind, RenderOptions, SourceFile,
};
use diagrs_core::UmlPresentation;

const PLACEMENT: &str = include_str!("../fixtures/annotations/placement.puml");
const BANDS: &str = include_str!("../fixtures/annotations/bands.puml");

fn app() -> Application {
    let font =
        diagrs::graphics::Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice())
            .unwrap();
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_pipeline(diagrs::structural_pipeline(font.clone()))
        .unwrap();
    app.register_pipeline(diagrs::sequence_pipeline(font.clone()))
        .unwrap();
    app.register_pipeline(diagrs::activity_pipeline(font.clone()))
        .unwrap();
    app.register_uml_renderers(&font).unwrap();
    app
}

fn analyze(app: &Application, text: &str) -> (SourceFile, Vec<Block>) {
    let source = SourceFile::new("annotations.puml", text);
    let blocks = app.analyze(NOTATION, &source).unwrap();
    (source, blocks)
}

fn positioned(items: &[Item], offset: Point) -> Vec<(&Item, Point)> {
    let mut result = Vec::new();
    for item in items {
        result.push((item, offset));
        match &item.paint {
            Paint::Group {
                offset: local,
                items,
                ..
            } => result.extend(positioned(items, offset.offset(*local))),
            Paint::Link { items, .. } => result.extend(positioned(items, offset)),
            _ => {}
        }
    }
    result
}

fn text_rect(items: &[Item], expected: &str) -> Option<Rect> {
    positioned(items, Point::default())
        .into_iter()
        .find_map(|(item, offset)| {
            let Paint::Text { origin, text, .. } = &item.paint else {
                return None;
            };
            text.lines
                .iter()
                .any(|line| line.text == expected)
                .then_some(Rect {
                    origin: origin.offset(offset),
                    size: text.size,
                })
        })
}

fn right(rect: Rect) -> f64 {
    rect.origin.x + rect.size.width
}

fn bottom(rect: Rect) -> f64 {
    rect.origin.y + rect.size.height
}

#[test]
fn across_and_bare_side_keep_their_own_targets_sources_and_rows() {
    let app = app();
    let (source, blocks) = analyze(&app, PLACEMENT);
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let model = block.model::<Sequence>().unwrap();
    let data = block.presentation::<Presentation>().unwrap();
    let notes = &data.document.annotations;
    assert_eq!(model.participants.len(), 3);
    assert_eq!(notes.len(), 6);
    for note in &notes[..2] {
        assert_eq!(note.placement, "across");
        assert_eq!(
            note.targets,
            [ParticipantId(0), ParticipantId(1), ParticipantId(2)]
        );
    }
    for note in &notes[2..4] {
        assert_eq!(note.placement, "right");
        assert_eq!(note.targets, [ParticipantId(1)]);
    }
    assert_eq!(
        source.slice(&notes[0].origin.authored),
        Some("note across: **Stock report**")
    );
    let inline = &notes[0].rich.as_ref().unwrap().blocks[0];
    let RichBlock::Paragraph(runs) = &inline.value else {
        panic!("Expected inline rich text")
    };
    assert_eq!(
        source.slice(runs[0].origins[0].source.as_ref().unwrap()),
        Some("**Stock report**")
    );
    assert_eq!(source.slice(&notes[1].origin.authored), Some("note across"));
    let RichBlock::Table(rows) = &notes[1].rich.as_ref().unwrap().blocks[0].value else {
        panic!("Expected a measured note table");
    };
    assert_eq!(rows.len(), 2);
    let cell = &rows[1].cells[1].content[0];
    assert_eq!(
        source.slice(cell.origins[0].source.as_ref().unwrap()),
        Some("17")
    );

    assert_eq!(data.message_notes.len(), 2);
    let dispatch = data.message_notes[&4];
    let delay = data.message_notes[&5];
    assert_ne!(dispatch, delay);
    assert_eq!(notes[4].style.fill.as_ref().unwrap().value, [255, 99, 71]);
    assert_eq!(notes[5].style.fill.as_ref().unwrap().value, [0, 255, 255]);
    assert_eq!(
        source.slice(&notes[4].origin.authored),
        Some("note left #tomato: Dispatch receipt")
    );
    assert_eq!(
        source.slice(&notes[5].origin.authored),
        Some("note right #cyan")
    );

    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let placed = prepared.placement::<PlacedSequence>().unwrap();
    let (left, rightmost) = placed.participants.values().fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(left, right), part| {
            let x = part.lifeline[0].x;
            (left.min(x), right.max(x))
        },
    );
    let items = positioned(&prepared.scene.items, Point::default());
    let across: Vec<_> = items
        .iter()
        .filter_map(|(item, offset)| {
            let Paint::Path {
                commands,
                fill: Some(Color(255, 249, 218)),
                ..
            } = &item.paint
            else {
                return None;
            };
            let [
                PathCommand::Move(top_left),
                PathCommand::Line(_),
                PathCommand::Line(_),
                PathCommand::Line(bottom_right),
                PathCommand::Line(_),
                PathCommand::Close,
            ] = commands.as_slice() else {
                return None;
            };
            let width = bottom_right.x - top_left.x;
            (width > rightmost - left).then_some(Rect {
                origin: top_left.offset(*offset),
                size: Size {
                    width,
                    height: bottom_right.y - top_left.y,
                },
            })
        })
        .collect();
    assert_eq!(across.len(), 2);
    assert!(across
        .iter()
        .all(|note| note.origin.x < left && right(*note) > rightmost));
    assert!(bottom(across[0]) < across[1].origin.y);
    assert!(across[0].size.height < across[1].size.height);

    let scene = &prepared.scene.items;
    let dispatch = text_rect(scene, "Dispatch").unwrap();
    let delay = text_rect(scene, "Delay").unwrap();
    let left_receipt = text_rect(scene, "Dispatch receipt").unwrap();
    let right_receipt = text_rect(scene, "Delay receipt").unwrap();
    assert!(right(left_receipt) < dispatch.origin.x && left_receipt.origin.y > across[1].origin.y);
    assert!(
        right(delay) < right_receipt.origin.x && right_receipt.origin.y > left_receipt.origin.y
    );
    for fill in [Color(255, 99, 71), Color(0, 255, 255)] {
        assert!(items.iter().any(
            |(item, _)| matches!(item.paint, Paint::Path { fill: Some(value), .. } if value == fill)
        ));
    }
}

#[test]
fn scoped_class_notes_resolve_to_distinct_occurrences_and_preserve_relationships() {
    let app = app();
    let (source, blocks) = analyze(&app, PLACEMENT);
    let block = &blocks[1];
    let model = block.model::<Class>().unwrap();
    assert_eq!(model.graph().elements().len(), 3);
    assert_eq!(model.graph().relations().len(), 1);
    let presentation = block.presentation::<UmlPresentation>().unwrap();
    let notes = &presentation.document.annotations;
    assert_eq!(notes[0].targets, notes[2].targets);
    assert_ne!(notes[0].targets, notes[3].targets);
    assert_eq!(notes[0].placement, "left");
    assert_eq!(notes[2].placement, "right");
    assert_eq!(
        source.slice(&notes[2].origin.authored),
        Some("note right of Quarry.Basalt")
    );
    assert_eq!(presentation.document.relationship_notes.get(&4), Some(&0));
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let view = prepared.view::<Diagram<ClassObject>>().unwrap();
    let scene = positioned(&prepared.scene.items, Point::default());
    let label_owner = |text| {
        scene
            .iter()
            .find_map(|(item, _)| {
                let Paint::Text { text: measured, .. } = &item.paint else {
                    return None;
                };
                (measured.lines[0].text == text)
                    .then_some(item.occurrence)
                    .flatten()
            })
            .unwrap()
    };
    let local = label_owner("Local material");
    assert_eq!(local, label_owner("Grade"));
    assert_ne!(local, label_owner("Catalog material"));
    assert_ne!(
        view.object(local),
        view.object(label_owner("Delivery record"))
    );
}

#[test]
fn legends_and_overrides_follow_the_canvas_in_each_band_position() {
    let app = app();
    for (input, index, legend, label) in [
        (PLACEMENT, 1, "Materials key", "Supplied to"),
        (PLACEMENT, 2, "Ledger key", "Logged in"),
        (BANDS, 0, "Status key", "Transfer"),
    ] {
        let (_, blocks) = analyze(&app, input);
        let prepared = app
            .prepare(&blocks[index], RenderOptions::default())
            .unwrap();
        let scene = &prepared.scene;
        let key = text_rect(&scene.items, legend).unwrap();
        let graph = text_rect(&scene.items, label).unwrap();
        assert!(right(key) <= scene.size.width && bottom(key) <= scene.size.height);
        if input == PLACEMENT {
            assert!(key.origin.y > bottom(graph));
        } else {
            let top = text_rect(&scene.items, "DispatchHeader").unwrap();
            let title = text_rect(&scene.items, "Quarry Dispatch").unwrap();
            let caption = text_rect(&scene.items, "Dispatch summary").unwrap();
            let footer = text_rect(&scene.items, "DispatchFooter").unwrap();
            assert!(top.origin.y < title.origin.y && title.origin.y < key.origin.y);
            assert!(key.origin.y < graph.origin.y && graph.origin.y < caption.origin.y);
            assert!(caption.origin.y < footer.origin.y);
            let final_artifact = app.render(&blocks[index], None, &Svg).unwrap().artifact;
            assert!(!str::from_utf8(&final_artifact.bytes)
                .unwrap()
                .contains("Replaced"));
        }
    }
    for prefix in ["legend left", "legend right"] {
        let input = format!("@startuml\nobject \"A wide catalog specimen designation\" as S\n{prefix}\nKey\nend legend\n@enduml\n");
        let (_, blocks) = analyze(&app, &input);
        let prepared = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
        let key = text_rect(&prepared.scene.items, "Key").unwrap();
        if prefix == "legend right" {
            assert!((prepared.scene.size.width - right(key) - 12.0).abs() < 0.01);
        } else {
            assert_eq!(key.origin.x, 12.0);
        }
    }
    let phrase = "A specimen catalog reference key";
    let narrow = "@startuml\nobject Ore\n@enduml\n";
    let wide = format!("@startuml\nobject Ore\nlegend right\n{phrase}\nendlegend\n@enduml\n");
    let (_, original) = analyze(&app, narrow);
    let (_, annotated) = analyze(&app, &wide);
    let before = app.prepare(&original[0], RenderOptions::default()).unwrap();
    let after = app
        .prepare(&annotated[0], RenderOptions::default())
        .unwrap();
    let key = text_rect(&after.scene.items, phrase).unwrap();
    assert!(after.scene.size.width > before.scene.size.width);
    assert!((after.scene.size.width - right(key) - 12.0).abs() < 0.01);
    assert!(bottom(key) < after.scene.size.height);
}

#[test]
fn relationship_note_keeps_the_transition_label_visible() {
    let app = app();
    let (_, blocks) = analyze(&app, BANDS);
    let state = &blocks[1];
    let prepared = app.prepare(state, RenderOptions::default()).unwrap();
    let scene = &prepared.scene.items;
    let label = text_rect(scene, "Loaded").unwrap();
    let note = text_rect(scene, "Sign-off").unwrap();
    assert!(right(note) < label.origin.x);
}

#[test]
fn activity_and_timing_notes_are_presentation_without_new_facts() {
    let app = app();
    let (_, blocks) = analyze(&app, BANDS);
    let activity = &blocks[2];
    let data = activity.presentation::<ActivityPresentation>().unwrap();
    let model = activity.model::<Activity>().unwrap();
    assert_eq!(model.nodes.len(), 4);
    assert_eq!(model.flows.len(), 3);
    let notes = &data.document.annotations;
    assert_eq!(notes[0].targets, [NodeId(1)]);
    assert_eq!(notes[1].targets, [NodeId(1)]);
    assert!(notes[1].without_leader);
    let prepared = app.prepare(activity, RenderOptions::default()).unwrap();
    let scene = &prepared.scene.items;
    let node = text_rect(scene, "Inspect specimen").unwrap();
    assert!(right(text_rect(scene, "Sample retained").unwrap()) < node.origin.x);
    assert!(text_rect(scene, "Check sample").unwrap().origin.x > right(node));

    let timing = &blocks[3];
    let data = timing.presentation::<TimingPresentation>().unwrap();
    assert_eq!(
        data.note_times.values().copied().collect::<Vec<_>>(),
        [Time(10), Time(20)]
    );
    assert_eq!(timing.model::<Timing>().unwrap().events.len(), 2);
    let prepared = app.prepare(timing, RenderOptions::default()).unwrap();
    let scene = &prepared.scene.items;
    let pending = text_rect(scene, "Pending").unwrap();
    let top = text_rect(scene, "Inspect").unwrap();
    let bottom_note = text_rect(scene, "Lot index").unwrap();
    assert!(bottom(top) < pending.origin.y);
    assert!(
        bottom_note.origin.y > bottom(pending) && bottom(bottom_note) <= prepared.scene.size.height
    );
    assert!(bottom_note.origin.x > top.origin.x);
}

#[test]
fn invalid_annotations_keep_their_locations_and_valid_siblings() {
    let app = app();
    for (family, annotation, needle) in [
        (
            "class Cedar",
            "note right of Quarry::Cedar: Bad",
            "Quarry::Cedar",
        ),
        (
            "class Cedar",
            "note right of Missing\nnot found\nend note",
            "Missing",
        ),
        ("class Cedar", "note on link: Bad", "note on link"),
        (
            "participant Cedar",
            "note across\nunterminated",
            "note across",
        ),
        ("object Cedar", "legend\nunterminated", "legend"),
        (
            "class Cedar",
            "note right of Cedar: <img:chip.jpg>",
            "<img:chip.jpg>",
        ),
    ] {
        let input = format!("@startuml\n{family}\n{annotation}\n@enduml\n@startuml\nCedar -> Quarry : ValidSibling\n@enduml\n");
        let (source, blocks) = analyze(&app, &input);
        assert!(blocks[0].validate_strict().is_err(), "{annotation}");
        assert!(
            blocks[0].diagnostics().iter().any(|diagnostic| {
                diagnostic
                    .source
                    .as_ref()
                    .and_then(|span| source.slice(span))
                    .is_some_and(|line| line.contains(needle))
            }),
            "{annotation}: {:?}",
            blocks[0].diagnostics()
        );
        if annotation.contains("img") {
            assert!(blocks[0]
                .diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.kind == DiagnosticKind::PolicyDenied));
        }
        blocks[1].validate_strict().unwrap();
        let prepared = app.prepare(&blocks[1], RenderOptions::default()).unwrap();
        assert!(text_rect(&prepared.scene.items, "ValidSibling").is_some());
    }
}

#[test]
fn multiline_class_member_notes_point_to_member_rows() {
    let app = app();
    let (source, blocks) = analyze(&app, concat!(
        "@startuml\nclass Basalt {\n  size : int\n  ping(timeout: int)\n  ping(delay: Duration)\n}\n",
        "note right: Last classifier\n",
        "note left of Basalt::size\n**Size field**\nend note\n",
        "note right of Basalt::\"ping(timeout: int)\"\n**First operation**\nend note\n",
        "note left of Basalt::absent\nIgnored member note\nend note\n",
        "@enduml\n"
    ));
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let model = block.model::<Class>().unwrap();
    assert_eq!(model.members().len(), 3);
    let data = block.presentation::<UmlPresentation>().unwrap();
    let notes = &data.document.annotations;
    assert_eq!(notes[1].targets, [diagrs_core::UmlNodeKey::Member(0)]);
    assert_eq!(notes[2].targets, [diagrs_core::UmlNodeKey::Member(1)]);
    assert!(notes[3].suppressed);
    assert_eq!(notes[0].targets, [diagrs_core::UmlNodeKey::Element(0)]);
    assert_eq!(
        source.slice(&notes[2].origin.authored),
        Some("note right of Basalt::\"ping(timeout: int)\"")
    );
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let view = prepared.view::<Diagram<ClassObject>>().unwrap();
    for (item, _) in positioned(&prepared.scene.items, Point::default()) {
        let Paint::Text { text, .. } = &item.paint else {
            continue;
        };
        if let Some(expected) = match text.lines[0].text.as_str() {
            "Size field" => Some(model.members()[0].id),
            "First operation" => Some(model.members()[1].id),
            _ => None,
        } {
            assert_eq!(
                view.object(item.occurrence.unwrap()),
                Some(&ClassObject::Member(expected))
            );
        }
    }
    let scene = &prepared.scene.items;
    let field_note = text_rect(scene, "Size field").unwrap();
    let op_note = text_rect(scene, "First operation").unwrap();
    let classifier = text_rect(scene, "Basalt").unwrap();
    assert!(right(field_note) < classifier.origin.x);
    assert!(right(classifier) < op_note.origin.x);
    assert!(text_rect(scene, "Ignored member note").is_none());
}

#[test]
fn named_note_links_keep_both_targets_out_of_the_class_relationship_inventory() {
    let app = app();
    let (source, blocks) = analyze(
        &app,
        concat!(
            "@startuml\nclass Quarry\nclass Foundry\n",
            "note \"**Catalog memo**\" as Memo\nMemo .. Quarry\nMemo .. Foundry\n",
            "Quarry --> Foundry\n@enduml\n"
        ),
    );
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let model = block.model::<Class>().unwrap();
    assert_eq!(model.graph().elements().len(), 2);
    assert_eq!(model.graph().relations().len(), 1);
    let annotations = &block
        .presentation::<UmlPresentation>()
        .unwrap()
        .document
        .annotations;
    let [note] = annotations.as_slice() else {
        panic!("Expected a named note")
    };
    assert_eq!(note.note_alias.as_deref(), Some("Memo"));
    assert_eq!(
        note.targets,
        [
            diagrs_core::UmlNodeKey::Element(0),
            diagrs_core::UmlNodeKey::Element(1)
        ]
    );
    assert_eq!(
        source.slice(&note.origin.authored),
        Some("note \"**Catalog memo**\" as Memo")
    );
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let scene = positioned(&prepared.scene.items, Point::default());
    let leaders: Vec<_> = scene
        .iter()
        .filter_map(|(item, _)| match item.paint {
            Paint::StyledPath {
                dash: Some(diagrs_core::DashPattern::DASHED),
                fill: None,
                ..
            } => item.occurrence,
            _ => None,
        })
        .collect();
    assert_eq!(leaders.len(), 2);
    assert_ne!(leaders[0], leaders[1]);
}

#[test]
fn sequence_shapes_keep_their_annotation_rows_and_authored_form() {
    let app = app();
    let (_, blocks) = analyze(
        &app,
        concat!(
            "@startuml\nparticipant Surveyor\nparticipant Foundry\n",
            "Surveyor -> Foundry: Sample\nhnote over Surveyor: Inspect\n",
            "rnote across\nLog result\nend note\n@enduml\n"
        ),
    );
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let document = &block.presentation::<Presentation>().unwrap().document;
    let [hex, rectangle] = document.annotations.as_slice() else {
        panic!("Expected two shape notes")
    };
    assert_eq!(hex.note_shape, diagrs_core::NoteShape::Hexagon);
    assert_eq!(rectangle.note_shape, diagrs_core::NoteShape::Rectangle);
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let scene = &prepared.scene.items;
    assert!(
        text_rect(scene, "Inspect").unwrap().origin.y
            < text_rect(scene, "Log result").unwrap().origin.y
    );
    let edges: Vec<_> = positioned(scene, Point::default())
        .iter()
        .filter_map(|(item, _)| {
            let Paint::Path {
                fill: Some(Color(255, 249, 218)),
                commands,
                ..
            } = &item.paint
            else {
                return None;
            };
            Some(commands.len())
        })
        .collect();
    assert_eq!(edges, [7, 5]);
}

#[test]
fn shared_bands_export_in_all_nine_families() {
    let app = app();
    let sources = [
        "participant A\nparticipant B\nA -> B: GraphMarker",
        "component A\ncomponent B\nA --> B: GraphMarker",
        "class A\nclass B\nA --> B: GraphMarker",
        "object A\nobject B\nA --> B: GraphMarker",
        "node A\nartifact B\nA --> B: GraphMarker",
        "actor A\nusecase B\nA --> B: GraphMarker",
        "state A\nstate B\nA --> B: GraphMarker",
        "start\n:GraphMarker;\nstop",
        "concise \"GraphMarker\" as A\n@0\nA is Idle",
    ];
    for source in sources {
        let input = format!(
            "@startuml\nright header Head\ntitle Main\n{source}\nlegend bottom right\n**LegendMarker**\nendlegend\ncaption CaptionMarker\nleft footer Foot\n@enduml\n"
        );
        let (_, blocks) = analyze(&app, &input);
        let prepared = app
            .prepare(&blocks[0], RenderOptions::default())
            .unwrap_or_else(|error| panic!("Could not render {source}: {error:?}"));
        let scene = &prepared.scene;
        let y = |text| {
            text_rect(&scene.items, text)
                .unwrap_or_else(|| panic!("Missing {text} in {source}"))
                .origin
                .y
        };
        let ends = [
            "Head",
            "Main",
            "GraphMarker",
            "LegendMarker",
            "CaptionMarker",
            "Foot",
        ];
        assert!(
            ends.windows(2).all(|pair| y(pair[0]) < y(pair[1])),
            "{source}"
        );
    }
}

#[test]
fn notes_accept_authored_implicit_participants_and_braced_entity_bodies() {
    let app = app();
    let (_, blocks) = analyze(
        &app,
        concat!(
            "@startuml\nparticipant Surveyor\nnote right Foundry: Receiving\n@enduml\n",
            "@startuml\nclass Quarry\nnote left of Quarry {\n**Inspect**\n}\nclass Foundry\nQuarry --> Foundry\n@enduml\n"
        ),
    );
    let sequence = &blocks[0];
    sequence.validate_strict().unwrap();
    let model = sequence.model::<Sequence>().unwrap();
    assert_eq!(model.participants.len(), 2);
    assert_eq!(model.participants[1].name, "Foundry");
    assert!(model.participants[1].implicit);
    assert_eq!(
        sequence
            .presentation::<Presentation>()
            .unwrap()
            .document
            .annotations[0]
            .targets,
        [ParticipantId(1)]
    );
    let class = &blocks[1];
    let prepared = app.prepare(class, RenderOptions::default()).unwrap();
    assert_eq!(class.model::<Class>().unwrap().graph().relations().len(), 1);
    assert!(text_rect(&prepared.scene.items, "Inspect").is_some());
}

#[test]
fn colored_side_notes_follow_the_java_grouping_boundaries() {
    let app = app();
    let (_, blocks) = analyze(
        &app,
        concat!(
            "@startuml\nA -> B: Before\nalt Test\nnote right #tomato: Entry receipt\n",
            "C -> D: Within\nelse Empty\nnote right #cyan: Omitted receipt\nend\n",
            "note left #tomato: Closing receipt\nA -> B: After\n@enduml\n"
        ),
    );
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let presentation = block.presentation::<Presentation>().unwrap();
    assert_eq!(presentation.message_notes.len(), 1);
    assert_eq!(presentation.fragment_notes.len(), 1);
    assert!(presentation.message_notes.contains_key(&0));
    assert!(presentation.fragment_notes.contains_key(&2));
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let scene = &prepared.scene.items;
    assert!(text_rect(scene, "Entry receipt").is_some());
    assert!(text_rect(scene, "Closing receipt").is_some());
    assert!(text_rect(scene, "Omitted receipt").is_none());
}

#[test]
fn activity_final_and_implicit_classifiers_can_host_following_notes() {
    let app = app();
    let (_, blocks) = analyze(
        &app,
        concat!(
            "@startuml\nstart\n:Inspect;\nstop\nnote right: Terminal receipt\n@enduml\n",
            "@startuml\nclass Quarry\nQuarry *-- Foundry\nnote right: Implicit foundry\n@enduml\n",
            "@startuml\nclass Quarry\nnote right of Foundry: Forward note\nclass Foundry\n@enduml\n",
            "@startuml\nclass Quarry\nQuarry *-- Foundry\nnote right of Foundry: Available note\nclass Foundry\n@enduml\n",
            "@startuml\nclass Quarry\nQuarry *-- Foundry\nnote right: Latest note\nclass Foundry\n@enduml\n"
        ),
    );
    let activity = &blocks[0];
    let prepared = app.prepare(activity, RenderOptions::default()).unwrap();
    let note = &activity
        .presentation::<ActivityPresentation>()
        .unwrap()
        .document
        .annotations[0];
    assert_eq!(note.targets, [NodeId(2)]);
    assert!(text_rect(&prepared.scene.items, "Terminal receipt").is_some());

    let class = &blocks[1];
    let prepared = app.prepare(class, RenderOptions::default()).unwrap();
    let model = class.model::<Class>().unwrap();
    let note = &class
        .presentation::<UmlPresentation>()
        .unwrap()
        .document
        .annotations[0];
    let to = model.graph().relations()[0].to;
    assert_eq!(note.targets, [diagrs_core::UmlNodeKey::Element(to.index())]);
    assert!(text_rect(&prepared.scene.items, "Implicit foundry").is_some());

    assert!(blocks[2].validate_strict().is_err());
    assert!(blocks[2]
        .diagnostics()
        .iter()
        .any(|diag| diag.kind == DiagnosticKind::Resolution));
    for (block, label) in blocks[3..].iter().zip(["Available note", "Latest note"]) {
        block.validate_strict().unwrap();
        let data = block.presentation::<UmlPresentation>().unwrap();
        let model = block.model::<Class>().unwrap();
        let target = model.graph().relations()[0].to.index();
        assert_eq!(
            data.document.annotations[0].targets,
            [diagrs_core::UmlNodeKey::Element(target)]
        );
        let prepared = app.prepare(block, RenderOptions::default()).unwrap();
        assert!(text_rect(&prepared.scene.items, label).is_some());
    }
}

#[test]
fn compact_sequence_side_notes_keep_host_text_and_source_boundaries() {
    use diagrs::{plantuml::Document, sequence::Model};

    let app = app();
    let (source, blocks) = analyze(
        &app,
        include_str!("../../plantuml-baseline/cases/sequence-statement-gaps/input.puml"),
    );
    assert_eq!(blocks.len(), 7);

    for (index, labels, host, header, side, fill) in [
        (
            0,
            &["Request", "Reply"][..],
            0,
            "noteleft #PaleGreen",
            "left",
            Some([152, 251, 152]),
        ),
        (
            1,
            &["Offer", "Receipt", "File"][..],
            1,
            "noteright #LightBlue",
            "right",
            Some([173, 216, 230]),
        ),
        (2, &["Open", "Closed"][..], 0, "noteleft", "left", None),
    ] {
        let block = &blocks[index];
        block.validate_strict().unwrap();
        let model = block.model::<Sequence>().unwrap();
        let presentation = block.presentation::<Presentation>().unwrap();
        assert_eq!(model.participants.len(), 2);
        let messages: Vec<_> = model.messages_in(Model::ROOT).collect();
        assert_eq!(
            messages
                .iter()
                .map(|(_, m, _)| m.label.as_deref().unwrap())
                .collect::<Vec<_>>(),
            labels
        );
        let [note] = presentation.document.annotations.as_slice() else {
            panic!("expected one side note");
        };
        assert_eq!(note.placement, side);
        assert!(note.targets.is_empty());
        assert_eq!(source.slice(&note.origin.authored), Some(header));
        assert_eq!(note.style.fill.as_ref().map(|fill| fill.value), fill);
        assert_eq!(presentation.message_notes[&0], messages[host].0);

        let expected_lines = [
            &[
                "First feather",
                r"  Second \n literal",
                "Finch -> Wren : Inscription",
            ][..],
            &["  Ledger checked", "    Mark water proof"][..],
            &["", "Warm lamp", "", "Spare wick", ""][..],
        ][index];
        let rich = note.rich.as_ref().unwrap();
        assert_eq!(rich.plain_text(), expected_lines.join("\n"));
        assert_eq!(note.display, expected_lines.join("\n"));
        if index == 0 {
            assert_eq!(
                note.text,
                "    First **feather**\n      Second \\n literal\n    Finch -> Wren : Inscription"
            );
            let authored = rich.blocks[1].origins[0].source.as_ref().unwrap();
            assert_eq!(source.slice(authored), Some(r"Second \n literal"));
        }
        let prepared = app.prepare(block, RenderOptions::default()).unwrap();
        let scene = &prepared.scene.items;
        let first_visible = expected_lines.iter().find(|line| !line.is_empty()).unwrap();
        let note_rect = text_rect(scene, first_visible).unwrap();
        let host_rect = text_rect(scene, labels[host]).unwrap();
        let next_rect = text_rect(scene, labels[host + 1]).unwrap();
        assert!(bottom(note_rect) < next_rect.origin.y);
        if side == "left" {
            assert!(right(note_rect) < host_rect.origin.x);
        } else {
            assert!(note_rect.origin.x > right(host_rect));
        }
    }

    let scanned = Document::scan(&source);
    let expanded = scanned
        .expand(1, &|_: &std::path::Path, _: &std::path::Path| None)
        .unwrap();
    let continued = expanded
        .origin_map()
        .iter()
        .find(|entry| expanded.text().slice(&entry.expanded) == Some("Mark **water proof**"))
        .unwrap();
    assert_eq!(
        expanded
            .authored_fragments(&continued.expanded)
            .unwrap()
            .iter()
            .map(|span| source.slice(span).unwrap())
            .collect::<Vec<_>>(),
        ["Mark **water", " proof**"]
    );

    blocks[3].validate_strict().unwrap();
    assert!(blocks[3]
        .presentation::<Presentation>()
        .unwrap()
        .document
        .annotations
        .is_empty());
    for (index, expected) in [(4, "notelef #PaleGreen"), (5, "noteright #LightBlue")] {
        let diagnostics = blocks[index].validate_strict().unwrap_err();
        assert_eq!(
            source.slice(diagnostics[0].source.as_ref().unwrap()),
            Some(expected)
        );
    }
    let sibling = &blocks[6];
    sibling.validate_strict().unwrap();
    let scene = app
        .prepare(sibling, RenderOptions::default())
        .unwrap()
        .scene;
    assert!(text_rect(&scene.items, "Sibling recovered").is_some());
    assert!(text_rect(&scene.items, "Acknowledged").is_some());
    assert!(text_rect(&scene.items, "noteright #LightBlue").is_some());
}
