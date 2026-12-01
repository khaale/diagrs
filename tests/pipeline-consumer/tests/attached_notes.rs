#![cfg(all(feature = "render", feature = "sequence-render"))]

use std::io::Cursor;

use diagrs::{
    graphics::{
        Color, ExportOptions, Exporter, Font, Item, OccurrenceId, Paint, PathCommand, Point, Rect,
    },
    plantuml::{
        IncludeResolver, InputOptions, InputPermissions, PlantUml, ResourceError, ResourceRequest,
        NOTATION,
    },
    png::Png,
    sequence::presentation::PlacedSequence,
    structural::presentation::PlacedGraph,
    svg::Svg,
    Application, Prepared, RenderOptions, SourceFile,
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
    let source = SourceFile::new("notes.puml", format!("@startuml\n{text}\n@enduml\n"));
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_frontend(
        NOTATION,
        PlantUml::with_options(
            NoFetch,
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
    app.prepare(&blocks[0], RenderOptions::default()).unwrap()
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
        .find_map(|item| match item.paint {
            Paint::Box {
                fill: NOTE, bounds, ..
            } => Some((item.occurrence.unwrap(), bounds)),
            _ => None,
        })
        .unwrap()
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
    let png = Png::default()
        .export(&prepared.scene, &ExportOptions::default())
        .unwrap();
    let mut reader = png::Decoder::new(Cursor::new(png.bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    pixels[..info.buffer_size()]
        .chunks_exact(4)
        .any(|pixel| pixel == color)
}

#[test]
fn structural_callout_moves_to_the_requested_side_and_target() {
    for (side, name, index) in [("right", "First", 0), ("left", "Last", 1)] {
        let prepared = prepare(&format!(
            "component First\ncomponent Last\nnote {side} of {name} : Picked"
        ));
        let (id, rect) = note(&prepared);
        assert_eq!(id, OccurrenceId(index));
        let target = prepared.placement::<PlacedGraph>().unwrap().nodes[&id].bounds;
        let (start, end) = pointer(&prepared, id).unwrap();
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
            .any(|node| node.has_tag_name("rect") && node.attribute("fill") == Some("#fff9da")));
        assert!(svg
            .descendants()
            .any(|node| node.attribute("stroke") == Some("#465b73")
                && node
                    .attribute("d")
                    .is_some_and(|path| path.starts_with(&format!("M{} {} ", start.x, start.y)))));
        assert!(png_contains(&prepared, [255, 249, 218, 255]));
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
            let (start, end) = pointer(&prepared, id).unwrap();
            assert_eq!(start.x, line[0].x);
            assert!((line[0].y..=line[1].y).contains(&start.y));
            assert_eq!(end.x > start.x, placement == "right of");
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
fn links_are_styled_in_both_formats_and_only_https_is_clickable() {
    let prepared = prepare(concat!(
        "component Billing [[https://example.invalid/billing Runbook]]\n",
        "note right of Billing : Read [[https://example.invalid/ops?x=3&y=4 operations guide]] ",
        "and [[javascript:alert(1) unsafe]]: [[http://example.invalid ordinary text]].",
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
    assert_eq!(links.len(), 2);
    assert_eq!(
        links[0].attribute("href"),
        Some("https://example.invalid/billing")
    );
    assert!(links[0]
        .descendants()
        .any(|node| node.has_tag_name("title") && node.text() == Some("Runbook")));
    assert_eq!(
        links[1].attribute("href"),
        Some("https://example.invalid/ops?x=3&y=4")
    );
    assert!(links[1]
        .descendants()
        .any(|node| node.has_tag_name("title") && node.text() == Some("operations guide")));
    assert!(links[1]
        .descendants()
        .any(|node| node.attribute("stroke") == Some("#004c9e")));
    assert!(svg.descendants().any(|node| node.has_tag_name("title")
        && node
            .text()
            .is_some_and(|s| s.contains("unsafe") && s.contains("ordinary text"))));
    assert!(png_contains(&prepared, [0, 76, 158, 255]));
}
