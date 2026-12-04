#![cfg(all(feature = "render", feature = "sequence-render"))]

use std::io::Cursor;

use diagrs::{
    graphics::{
        Color, ExportOptions, Exporter, Font, Item, OccurrenceId, Paint, PathCommand, Point, Rect,
        Size,
    },
    plantuml::{
        BundledLibraries, IncludeResolver, InputOptions, InputPermissions, PlantUml, ResourceError,
        ResourceRequest, NOTATION,
    },
    png::Png,
    sequence::presentation::PlacedSequence,
    structural::presentation::PlacedGraph,
    svg::Svg,
    Application, DiagnosticKind, Prepared, RenderOptions, SourceFile,
};

const NOTE: Color = Color(255, 249, 218);

struct NoFetch;

impl IncludeResolver for NoFetch {
    fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        panic!("links are navigation data and must not dispatch resource requests")
    }
}

fn prepare(text: &str) -> Prepared {
    prepare_with_permissions(
        text,
        InputPermissions {
            urls: true,
            ..Default::default()
        },
    )
}

fn prepare_with_permissions(text: &str, permissions: InputPermissions) -> Prepared {
    prepare_with_resolver(text, permissions, NoFetch)
}

fn prepare_with_resolver(
    text: &str,
    permissions: InputPermissions,
    resolver: impl IncludeResolver + 'static,
) -> Prepared {
    let source = SourceFile::new("notes.puml", format!("@startuml\n{text}\n@enduml\n"));
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_frontend(
        NOTATION,
        PlantUml::with_options(
            resolver,
            InputOptions {
                permissions,
                ..Default::default()
            },
        ),
    );
    app.register_pipeline(diagrs::structural_pipeline(font.clone()))
        .unwrap();
    app.register_pipeline(diagrs::sequence_pipeline(font))
        .unwrap();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let engine = blocks[0]
        .model::<diagrs::structural::Structural>()
        .is_some()
        .then_some("elk");
    app.prepare(
        &blocks[0],
        RenderOptions {
            engine,
            ..RenderOptions::default()
        },
    )
    .unwrap()
}

fn items(scene: &Prepared) -> Vec<&Item> {
    fn visit<'a>(items: &'a [Item], output: &mut Vec<&'a Item>) {
        for item in items {
            output.push(item);
            if let Paint::Group { items, .. } = &item.paint {
                visit(items, output);
            }
        }
    }
    let mut result = Vec::new();
    visit(&scene.scene.items, &mut result);
    result
}

fn note(prepared: &Prepared) -> (OccurrenceId, Rect) {
    items(prepared)
        .iter()
        .find_map(|item| Some((item.occurrence?, folded_note_bounds(item)?)))
        .unwrap()
}

fn folded_note_bounds(item: &Item) -> Option<Rect> {
    let Paint::Path {
        commands,
        fill: Some(NOTE),
        ..
    } = &item.paint
    else {
        return None;
    };
    let [PathCommand::Move(origin), PathCommand::Line(top_fold), PathCommand::Line(right_fold), PathCommand::Line(bottom_right), PathCommand::Line(bottom_left), PathCommand::Close] =
        commands.as_slice()
    else {
        return None;
    };
    assert_eq!(top_fold.y, origin.y);
    assert!(top_fold.x > origin.x && top_fold.x < right_fold.x);
    assert!(right_fold.y > origin.y && right_fold.y < bottom_right.y);
    assert_eq!(right_fold.x, bottom_right.x);
    assert_eq!(bottom_left.x, origin.x);
    assert_eq!(bottom_left.y, bottom_right.y);
    Some(Rect {
        origin: *origin,
        size: Size {
            width: bottom_right.x - origin.x,
            height: bottom_right.y - origin.y,
        },
    })
}

fn structural_note_leader(prepared: &Prepared, id: OccurrenceId) -> &[PathCommand] {
    items(prepared)
        .windows(2)
        .find_map(|pair| {
            let Paint::Box { bounds, .. } = pair[1].paint else {
                return None;
            };
            let Paint::Path {
                commands,
                fill: None,
                ..
            } = &pair[0].paint
            else {
                return None;
            };
            (pair[0].occurrence == Some(id)
                && pair[1].occurrence == Some(id)
                && bounds.size.width == 3.0
                && bounds.size.height == 3.0)
                .then_some(commands.as_slice())
        })
        .expect("note leader followed by its endpoint marker")
}

fn filled_callout(prepared: &Prepared, id: OccurrenceId) -> &[PathCommand] {
    items(prepared)
        .into_iter()
        .find_map(|item| match &item.paint {
            Paint::Path {
                commands,
                fill: Some(NOTE),
                ..
            } if item.occurrence == Some(id) && commands.len() == 9 => Some(commands.as_slice()),
            _ => None,
        })
        .expect("note body and pointer share one outline")
}

fn pointer(prepared: &Prepared, id: OccurrenceId) -> Option<(Point, Point)> {
    items(prepared).iter().find_map(|item| match &item.paint {
        Paint::Path { commands, .. } if item.occurrence == Some(id) => {
            let [PathCommand::Move(start), PathCommand::Line(_), PathCommand::Line(_), PathCommand::Line(end)] = commands.as_slice() else { return None };
            Some((*start, *end))
        }
        _ => None,
    })
}

fn png_contains(prepared: &Prepared, color: [u8; 4]) -> bool {
    png_any(prepared, |pixel| pixel == color)
}

fn png_any(prepared: &Prepared, predicate: impl FnMut(&[u8]) -> bool) -> bool {
    let png = Png::default()
        .export(&prepared.scene, &ExportOptions::default())
        .unwrap();
    let mut reader = png::Decoder::new(Cursor::new(png.bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    pixels[..info.buffer_size()].chunks_exact(4).any(predicate)
}

#[test]
fn structural_callout_moves_to_the_requested_side_and_target() {
    for (side, name, index) in [("right", "First", 0), ("left", "Last", 1)] {
        let prepared = prepare(&format!(
            "component First\ncomponent Last\nnote {side} of {name} : Picked"
        ));
        let id = OccurrenceId(index);
        let placed = prepared.placement::<PlacedGraph>().unwrap();
        let target = placed.nodes[&id].bounds;
        let geometry = placed
            .notes
            .get(&0)
            .expect("ELK should place the attached note");
        let rect = geometry.bounds;
        let start = geometry.leader[0];
        let end = *geometry.leader.last().unwrap();
        if side == "right" {
            assert_eq!(start.x, target.origin.x + target.size.width);
            assert!(rect.origin.x > start.x);
            assert_eq!(end.x, rect.origin.x);
        } else {
            assert_eq!(start.x, target.origin.x);
            assert!(rect.origin.x + rect.size.width < start.x);
            assert_eq!(end.x, rect.origin.x + rect.size.width);
        }
        assert_eq!(start.y, target.origin.y + target.size.height / 2.0);
        let svg = Svg
            .export(&prepared.scene, &ExportOptions::default())
            .unwrap();
        let svg = roxmltree::Document::parse(str::from_utf8(&svg.bytes).unwrap()).unwrap();
        assert!(svg
            .descendants()
            .any(|node| node.has_tag_name("path") && node.attribute("fill") == Some("#fff9da")));
        assert!(filled_callout(&prepared, id).contains(&PathCommand::Line(start)));
        assert!(png_contains(&prepared, [255, 249, 218, 255]));
    }
}

#[test]
fn structural_callout_terminates_on_the_painted_symbol() {
    let prepared = prepare("cloud \"Long enough name to see\" as X\nnote right of X : Footnote");
    let placement = prepared.placement::<PlacedGraph>().unwrap();
    let raw = placement.notes[&0].leader[0];
    let (id, _) = note(&prepared);
    let PathCommand::Move(rendered) = structural_note_leader(&prepared, id)[0] else {
        panic!("expected leader departure");
    };
    assert!(raw.x - rendered.x > 5.0);

    let prepared = prepare(
        "package \"Long enough to extend span to the right\" as X\nnote top of X : Footnote",
    );
    let id = OccurrenceId(0);
    let card = prepared.placement::<PlacedGraph>().unwrap().nodes[&id].bounds;
    let PathCommand::Line(tip) = filled_callout(&prepared, id)[5] else {
        panic!("expected top note pointer");
    };
    assert!((tip.x - card.origin.x - card.size.width / 2.0).abs() < 1e-5);
    assert!(tip.y - card.origin.y > 15.0);
}

#[test]
fn structural_callout_keeps_actor_leader_orthogonal() {
    let prepared = prepare("component X\nactor \"Small\" as Z\nnote right of Z : Footnote");
    let (id, _) = note(&prepared);
    assert!(prepared
        .placement::<PlacedGraph>()
        .unwrap()
        .notes
        .contains_key(&0));
    let leader = structural_note_leader(&prepared, id);
    for pair in leader.windows(2) {
        let start = match pair[0] {
            PathCommand::Move(point) | PathCommand::Line(point) => point,
            _ => panic!("expected a straight segment"),
        };
        let PathCommand::Line(end) = pair[1] else {
            panic!("expected a straight segment");
        };
        assert!((start.x - end.x).abs() < 1e-5 || (start.y - end.y).abs() < 1e-5);
    }
}

#[test]
fn sequence_callouts_follow_lifelines_and_over_notes_span_both() {
    for (placement, target, index) in [
        ("right of", "A", 0),
        ("left of", "B", 1),
        ("over", "A, B", 0),
    ] {
        let prepared = prepare(&format!(
            "participant A\nparticipant B\nA -> B : request\nnote {placement} {target} : Picked"
        ));
        let (id, rect) = note(&prepared);
        assert_eq!(id, OccurrenceId(index));
        let diagram = prepared.placement::<PlacedSequence>().unwrap();
        let line = diagram.participants[&id].lifeline;
        let message = diagram.messages.values().next().unwrap();
        if placement == "over" {
            assert!(rect.origin.x < line[0].x);
            assert!(
                rect.origin.x + rect.size.width
                    > diagram.participants[&OccurrenceId(1)].lifeline[0].x
            );
            assert!(rect.origin.y > message.route[0].y);
            assert!(pointer(&prepared, id).is_none());
        } else {
            assert!(pointer(&prepared, id).is_none());
            if placement == "right of" {
                assert!(rect.origin.x > line[0].x);
            } else {
                assert!(rect.origin.x + rect.size.width < line[0].x);
            }
            assert!(
                rect.origin.y >= message.route[0].y + 8.0,
                "note overlaps the message route"
            );
        }
        assert!(png_contains(&prepared, [255, 249, 218, 255]));
    }
}

#[test]
fn sequence_notes_reserve_rows_in_expanded_command_order() {
    let before = prepare("participant A\nparticipant B\nnote over A, B : Before\nA -> B : request");
    let (_, rect) = note(&before);
    let first = before
        .placement::<PlacedSequence>()
        .unwrap()
        .messages
        .values()
        .next()
        .unwrap();
    assert!(rect.origin.y + rect.size.height < first.route[0].y);

    let between = prepare_with_permissions(
        concat!(
            "!procedure $detail()\nnote over A, B : During\n!endprocedure\n",
            "participant A\nparticipant B\nA -> B : first\n$detail()\nB -> A : second"
        ),
        InputPermissions {
            macros_and_procedures: true,
            ..Default::default()
        },
    );
    let (_, rect) = note(&between);
    let mut messages = between
        .placement::<PlacedSequence>()
        .unwrap()
        .messages
        .values();
    let first = messages.next().unwrap();
    let second = messages.next().unwrap();
    assert!(first.route[0].y < rect.origin.y);
    assert!(rect.origin.y + rect.size.height < second.route[0].y);
    assert!(png_contains(&between, [255, 249, 218, 255]));
}

#[test]
fn folded_sequence_notes_keep_content_clear_of_the_seam() {
    let fixture = include_str!("../fixtures/annotations/folded/near-fold.puml");
    let body = fixture
        .strip_prefix("@startuml\n")
        .unwrap()
        .strip_suffix("@enduml\n")
        .unwrap();
    let prepared = prepare(body);
    let scene = items(&prepared);
    let mut notes = 0;
    for window in scene.windows(3) {
        if folded_note_bounds(window[0]).is_none() {
            continue;
        }
        let Paint::Path {
            commands,
            fill: None,
            stroke: Some(_),
        } = &window[1].paint
        else {
            panic!("expected a stroked fold seam");
        };
        let [PathCommand::Move(fold), PathCommand::Line(corner), PathCommand::Line(_)] =
            commands.as_slice()
        else {
            panic!("expected an L-shaped fold seam");
        };
        assert_eq!(fold.x, corner.x);
        let Paint::Text { origin, text, .. } = &window[2].paint else {
            panic!("expected measured note content");
        };
        assert!(origin.x + text.size.width <= fold.x - 1.0);
        notes += 1;
    }
    assert_eq!(notes, 2);
}

#[test]
fn folded_standalone_note_viewport_contains_the_authored_border() {
    let fixture = include_str!("../fixtures/annotations/folded/standalone-stroke.puml");
    let body = fixture
        .strip_prefix("@startuml\n")
        .unwrap()
        .strip_suffix("@enduml\n")
        .unwrap();
    let prepared = prepare(body);
    let border_right = items(&prepared)
        .into_iter()
        .find_map(|item| {
            let Paint::StyledPath {
                commands,
                stroke: Some((Color(255, 0, 0), width)),
                fill: Some(_),
                ..
            } = &item.paint
            else {
                return None;
            };
            let PathCommand::Line(right_fold) = commands[2] else {
                panic!("expected the right edge of the folded outline");
            };
            Some(right_fold.x + width / 2.0)
        })
        .unwrap();
    assert!(border_right <= prepared.scene.size.width + 1e-9);
    let header_right = items(&prepared)
        .into_iter()
        .find_map(|item| match &item.paint {
            Paint::Text { origin, text, .. }
                if text
                    .lines
                    .first()
                    .is_some_and(|line| line.text == "Dispatch checklist") =>
            {
                Some(origin.x + text.size.width)
            }
            _ => None,
        })
        .unwrap();
    assert!((prepared.scene.size.width - header_right - 12.0).abs() < 1e-9);
}

#[test]
fn sequence_text_roles_and_compact_message_notes_keep_their_clearance() {
    use diagrs::graphics::FragmentPaint;

    let fixture = include_str!("../fixtures/compatibility/composition/sequence.puml");
    let body = fixture
        .strip_prefix("@startuml\n")
        .unwrap()
        .strip_suffix("@enduml\n")
        .unwrap();
    let prepared = prepare(body);
    let authored = prepare(&format!(
        "<style>\nparticipant {{\nHorizontalAlignment left\n}}\n</style>\n{body}"
    ));
    let line_starts = |prepared: &Prepared, first: &str| {
        items(prepared)
            .into_iter()
            .find_map(|item| match &item.paint {
                Paint::Text { text, .. }
                    if text.lines.first().is_some_and(|line| line.text == first) =>
                {
                    if text.rich.is_empty() {
                        Some(
                            text.lines
                                .iter()
                                .map(|line| {
                                    let Some(PathCommand::Move(at)) = line.outline.first() else {
                                        panic!("missing line outline");
                                    };
                                    at.x
                                })
                                .collect::<Vec<_>>(),
                        )
                    } else {
                        Some(
                            text.rich
                                .iter()
                                .filter_map(|part| {
                                    matches!(part.paint, FragmentPaint::Text(_))
                                        .then_some(part.bounds.origin.x)
                                })
                                .collect(),
                        )
                    }
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {first}"))
    };
    for role in [
        "Wide participant heading",
        "Wide service heading",
        "Wide delay caption",
    ] {
        let x = line_starts(&prepared, role);
        assert!(x[0] < x[1], "{role}");
    }
    for (diagram, role) in [
        (&authored, "Wide participant heading"),
        (&authored, "Wide service heading"),
        (&prepared, "Wide box heading"),
        (&prepared, "Wide divider heading"),
        (&prepared, "Wide request heading"),
        (&prepared, "Wide message note"),
        (&prepared, "Wide side note"),
    ] {
        let x = line_starts(diagram, role);
        assert!((x[0] - x[1]).abs() < 1e-9, "{role}");
    }

    let layout = prepared.placement::<PlacedSequence>().unwrap();
    let mut messages = layout.messages.iter();
    let (request_id, request) = messages.next().unwrap();
    let (_, short) = messages.next().unwrap();
    let (long_id, long) = messages.next().unwrap();
    let (following_id, following) = messages.next().unwrap();
    let scene = items(&prepared);
    let request_notes: Vec<_> = scene
        .iter()
        .filter(|item| item.occurrence == Some(*request_id))
        .filter_map(|item| folded_note_bounds(item))
        .collect();
    let [right, left, below] = request_notes.as_slice() else {
        panic!("expected both sides and the second left note");
    };
    assert!(left.origin.x + left.size.width < request.route[0].x);
    assert!(right.origin.x > request.route[1].x);
    assert!((right.origin.y - left.origin.y).abs() < 1e-9);
    assert!(left.origin.y + left.size.height < below.origin.y);

    let long_note = scene
        .iter()
        .filter(|item| item.occurrence == Some(*long_id))
        .find_map(|item| folded_note_bounds(item))
        .unwrap();
    let following_label = following.label.unwrap();
    let frame = layout.fragments.values().next().unwrap();
    assert!(!scene.iter().any(|item| item.occurrence == Some(*long_id)
        && matches!(item.paint, Paint::Box { bounds, .. }
            if bounds.size.width == 3.0 && bounds.size.height == 3.0)));
    assert!(long_note.origin.x > long.route[1].x);
    assert!(long_note.origin.y + long_note.size.height < following_label.y);
    assert!(long_note.origin.x + long_note.size.width < frame.origin.x + frame.size.width);
    assert!(long_note.origin.y + long_note.size.height < frame.origin.y + frame.size.height);
    assert_eq!(
        long.route[1].x - long.route[0].x,
        short.route[1].x - short.route[0].x
    );
    assert!(layout.event_rows[following_id] > long.route[3].y);
    assert!(png_contains(&prepared, [255, 249, 218, 255]));
}

#[test]
fn links_are_styled_in_both_formats_and_only_https_is_clickable() {
    for (declaration, note, card_count) in [
        ("component Billing", "note right of Billing", 1),
        ("participant Billing", "note over Billing", 2),
    ] {
        let prepared = prepare(&format!(
            "{declaration} [[https://example.invalid/billing Runbook]]
             {note} : Read [[https://example.invalid/ops?x=3&y=4 operations guide]]              and [[javascript:alert(1) unsafe]]: [[http://example.invalid ordinary text]]."
        ));
        let svg = Svg
            .export(&prepared.scene, &ExportOptions::default())
            .unwrap();
        let text = str::from_utf8(&svg.bytes).unwrap();
        assert!(text.contains("x=3&amp;y=4"));
        let svg = roxmltree::Document::parse(text).unwrap();
        let links: Vec<_> = svg
            .descendants()
            .filter(|node| node.has_tag_name("a"))
            .collect();
        assert_eq!(links.len(), card_count + 1);
        for card in &links[..card_count] {
            assert_eq!(
                card.attribute("href"),
                Some("https://example.invalid/billing")
            );
            assert!(card
                .descendants()
                .any(|node| node.has_tag_name("title") && node.text() == Some("Runbook")));
            assert!(card.descendants().any(|node| node.has_tag_name("rect")));
            assert!(!card
                .descendants()
                .any(|node| node.attribute("fill") == Some("#004c9e")
                    || node.attribute("stroke") == Some("#004c9e")));
        }
        let note_link = links[card_count];
        assert_eq!(
            note_link.attribute("href"),
            Some("https://example.invalid/ops?x=3&y=4")
        );
        assert!(note_link
            .descendants()
            .any(|node| node.has_tag_name("title") && node.text() == Some("operations guide")));
        assert!(note_link
            .descendants()
            .any(|node| node.attribute("stroke") == Some("#004c9e")));
        assert!(svg.descendants().any(|node| node.has_tag_name("title")
            && node
                .text()
                .is_some_and(|s| s.contains("unsafe") && s.contains("ordinary text"))));
        assert!(png_contains(&prepared, [0, 76, 158, 255]));
    }
}

#[test]
fn note_styles_override_properties_in_both_families() {
    for diagram in [
        "component Billing\nnote right of Billing : Review",
        "participant Billing\nnote over Billing : Review",
    ] {
        for (override_fill, expected, pixel) in [
            ("", "#90ee90", [144, 238, 144, 255]),
            (
                "skinparam NoteBackgroundColor #ffaaaa",
                "#ffaaaa",
                [255, 170, 170, 255],
            ),
        ] {
            let prepared = prepare(&format!(
                "skinparam note {{\n BackgroundColor LightGreen\n BorderColor #454645\n FontColor #454645\n}}\n{override_fill}\n{diagram}"
            ));
            let svg = Svg
                .export(&prepared.scene, &ExportOptions::default())
                .unwrap();
            let svg = roxmltree::Document::parse(str::from_utf8(&svg.bytes).unwrap()).unwrap();
            let note = svg
                .descendants()
                .find(|node| node.attribute("fill") == Some(expected))
                .unwrap();
            assert!(
                note.has_tag_name("path"),
                "styled note lacks a folded outline"
            );
            assert_eq!(note.attribute("stroke"), Some("#454645"));
            assert!(png_contains(&prepared, pixel));
            let fold = note.next_sibling_element().unwrap();
            assert_eq!(fold.attribute("fill"), Some("none"));
            assert_eq!(fold.attribute("stroke"), Some("#454645"));
            assert!(fold.attribute("d").unwrap().starts_with('M'));
            assert!(svg
                .descendants()
                .any(|node| node.attribute("fill") == Some("#454645")
                    && node.descendants().any(
                        |child| child.has_tag_name("title") && child.text() == Some("Review")
                    )));
        }
    }
}

#[test]
fn document_bands_follow_roles_and_legend_alignment() {
    for (side, header_directive, footer_directive) in [
        ("RIGHT", "header", "footer"),
        ("left", "LEFT header", "right footer"),
    ] {
        let prepared = prepare(&format!(
            "title Title\n{header_directive} Header\ncomponent Article\ncaption Caption wide enough for a right margin\n{footer_directive} Footer\nlegend {side}\nLegend\nendlegend"
        ));
        let band = |name| {
            prepared
                .scene
                .items
                .iter()
                .find_map(|item| match &item.paint {
                    Paint::Text { origin, text, .. } if text.lines[0].text == name => {
                        Some((*origin, text.size))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let (header, header_size) = band("Header");
        let (title, title_size) = band("Title");
        let (legend, size) = band("Legend");
        let (caption, caption_size) = band("Caption wide enough for a right margin");
        let (footer, footer_size) = band("Footer");
        let width = prepared.scene.size.width;
        for (origin, size) in [(title, title_size), (caption, caption_size)] {
            assert!((origin.x + size.width / 2.0 - width / 2.0).abs() < 0.01);
        }
        assert!(header.y < title.y);
        assert!(title.y < legend.y && legend.y < caption.y && caption.y < footer.y);
        if side == "RIGHT" {
            assert!((width - legend.x - size.width - 12.0).abs() < 0.01);
            assert!((width - header.x - header_size.width - 12.0).abs() < 0.01);
            assert!((footer.x + footer_size.width / 2.0 - width / 2.0).abs() < 0.01);
        } else {
            assert!((legend.x - 12.0).abs() < 0.01);
            assert!((header.x - 12.0).abs() < 0.01);
            assert!((width - footer.x - footer_size.width - 12.0).abs() < 0.01);
        }
    }
}

#[test]
fn legend_and_sequence_box_use_scoped_paint() {
    for (scope, diagram, label) in [
        (
            "Legend",
            "component Billing\nlegend right\nKey\nendlegend",
            "Key",
        ),
        (
            "SequenceBox",
            "skinparam SequenceBoxFontSize 20\nbox \"Billing boundary\"\nparticipant A\nend box\nbox \"Ledger boundary\"\nparticipant B\nend box",
            "Billing boundary",
        ),
    ] {
        let prepared = prepare(&format!(
            "skinparam {scope}BackgroundColor pink\nskinparam {scope}BorderColor purple\nskinparam {scope}FontColor green\n{diagram}"
        ));
        let svg = Svg
            .export(&prepared.scene, &ExportOptions::default())
            .unwrap();
        let svg = roxmltree::Document::parse(str::from_utf8(&svg.bytes).unwrap()).unwrap();
        assert_eq!(
            svg.descendants()
                .filter(|node| node.attribute("fill") == Some("#ffc0cb")
                    && node.attribute("stroke") == Some("#800080"))
                .count(),
            if scope == "SequenceBox" { 2 } else { 1 }
        );
        assert!(svg
            .descendants()
            .any(|node| node.attribute("fill") == Some("#008000")
                && node
                    .descendants()
                    .any(|child| child.has_tag_name("title") && child.text() == Some(label))));
        assert!(png_contains(&prepared, [255, 192, 203, 255]));
        if scope == "SequenceBox" {
            let mut frames = prepared
                .scene
                .items
                .iter()
                .filter_map(|item| match &item.paint {
                    Paint::Box {
                        bounds,
                        fill: Color(255, 192, 203),
                        ..
                    } => Some(bounds),
                    _ => None,
                });
            let frame = frames.next().unwrap();
            let next_frame = frames.next().unwrap();
            assert!(frame.origin.x + frame.size.width < next_frame.origin.x);
            let title = prepared
                .scene
                .items
                .iter()
                .find_map(|item| match &item.paint {
                    Paint::Text { origin, text, .. } if text.lines[0].text == label => {
                        Some((origin, text))
                    }
                    _ => None,
                })
                .unwrap();
            let frame_center = frame.origin.x + frame.size.width / 2.0;
            assert!((title.0.x + title.1.size.width / 2.0 - frame_center).abs() < 0.01);
            let participant = prepared
                .placement::<PlacedSequence>()
                .unwrap()
                .participants
                .values()
                .next()
                .unwrap();
            assert!(title.0.y + title.1.size.height <= participant.header.origin.y);
            assert!(frame.size.width > participant.header.size.width + 12.0);
            assert!(
                frame.origin.x >= 0.0
                    && frame.origin.x + frame.size.width <= prepared.scene.size.width
            );
        }
    }
}

#[test]
fn sequence_footboxes_follow_the_final_attached_note() {
    let body = concat!(
        "participant A\nparticipant B\nA -> B : request\n",
        "note over A, B : The final attached note can have enough words to wrap inside the sequence diagram.\n",
    );
    let shown = prepare(body);
    let hidden = prepare(&format!("{body}hide footbox"));
    let (_, note_bounds) = note(&shown);
    assert_eq!(note_bounds, note(&hidden).1);
    let layout = shown.placement::<PlacedSequence>().unwrap();
    assert!(layout.participants.values().all(|participant| {
        let footer = participant.footbox.unwrap();
        note_bounds.origin.y + note_bounds.size.height < footer.origin.y
    }));
}

#[test]
fn cerulean_respects_the_bundled_grant_and_authored_style_overrides() {
    let diagram = concat!(
        "<style>\ncomponent {\n BackgroundColor LightBlue\n BorderColor Navy\n",
        " FontColor DarkBlue\n FontSize 11\n}\n</style>\n",
        "component Billing\ncomponent Ledger\nBilling --> Ledger : uses\nnote right of Ledger : Details",
    );
    let themed = format!("!theme cerulean\n{diagram}");
    let source = SourceFile::new(
        "spring-style.puml",
        format!("@startuml\n{themed}\n@enduml\n"),
    );
    let mut denied = Application::new();
    denied.register_frontend(
        NOTATION,
        PlantUml::with_options(NoFetch, InputOptions::default()),
    );
    let rejected = denied.analyze(NOTATION, &source).unwrap();
    assert_eq!(
        rejected[0].diagnostics()[0].kind,
        DiagnosticKind::PolicyDenied
    );

    let default_theme = prepare_with_resolver(
        "!theme cerulean\ncomponent Billing",
        InputPermissions {
            bundled_libraries: true,
            ..Default::default()
        },
        BundledLibraries,
    );
    let default_svg = Svg
        .export(&default_theme.scene, &ExportOptions::default())
        .unwrap();
    let default_svg =
        roxmltree::Document::parse(str::from_utf8(&default_svg.bytes).unwrap()).unwrap();
    let mut gradients = default_svg
        .descendants()
        .filter(|node| node.has_tag_name("linearGradient"));
    assert!(gradients.next().is_some_and(|gradient| gradient
        .children()
        .filter_map(|node| node.attribute("stop-color"))
        .eq(["#59b6ec", "#2fa4e7"])));

    let mut bundled_only = Application::new();
    bundled_only.register_frontend(
        NOTATION,
        PlantUml::with_options(
            BundledLibraries,
            InputOptions {
                permissions: InputPermissions {
                    bundled_libraries: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        ),
    );
    bundled_only
        .register_family::<diagrs::structural::Structural>()
        .unwrap();
    let authored_tim = SourceFile::new(
        "authored-tim.puml",
        "@startuml\n!theme cerulean\n!$text = 1\ncomponent A\n@enduml\n",
    );
    let blocks = bundled_only.analyze(NOTATION, &authored_tim).unwrap();
    let [denial] = blocks[0].diagnostics() else {
        panic!("expected exactly one TIM denial")
    };
    assert_eq!(denial.kind, DiagnosticKind::PolicyDenied);
    assert!(denial.message.contains("functions_and_expressions"));

    let inherited_gradient = SourceFile::new(
        "arrow-background.puml",
        "@startuml\n<style>\nroot {\n BackgroundColor red-blue\n}\n</style>\ncomponent A\ncomponent B\nA --> B : uses\n@enduml\n",
    );
    let blocks = bundled_only.analyze(NOTATION, &inherited_gradient).unwrap();
    let arrow = &blocks[0]
        .presentation::<diagrs::structural::Presentation>()
        .unwrap()
        .relation_style;
    assert!(arrow.fill.is_none() && arrow.fill_end.is_none());

    for (with_theme, input) in [(true, themed.as_str()), (false, diagram)] {
        let prepared = prepare_with_resolver(
            input,
            InputPermissions {
                bundled_libraries: with_theme,
                ..Default::default()
            },
            BundledLibraries,
        );
        let svg = Svg
            .export(&prepared.scene, &ExportOptions::default())
            .unwrap();
        let svg = roxmltree::Document::parse(str::from_utf8(&svg.bytes).unwrap()).unwrap();
        let contains = |property, value| {
            svg.descendants()
                .any(|node| node.attribute(property) == Some(value))
        };
        assert!(contains("fill", "#add8e6"));
        assert!(contains("stroke", "#000080"));
        assert!(contains("fill", "#00008b"));
        assert!(png_contains(&prepared, [173, 216, 230, 255]));
        if with_theme {
            assert!(contains("stop-color", "#35638f"));
            assert!(contains("stop-color", "#033c73"));
            assert!(svg
                .descendants()
                .any(|node| node.attribute("stroke") == Some("#2fa4e7")
                    && node.attribute("stroke-width") == Some("3")));
            assert!(contains("fill", "#343a40"));
            assert!(png_contains(&prepared, [47, 164, 231, 255]));
            assert!(png_any(&prepared, |pixel| matches!(
                pixel,
                [20..=42, 69..=94, 122..=138, 255]
            )));
        } else {
            assert!(!contains("stop-color", "#35638f"));
            assert!(!contains("stroke", "#2fa4e7"));
            assert!(png_contains(&prepared, [255, 249, 218, 255]));
        }
    }
}
