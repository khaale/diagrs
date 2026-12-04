use diagrs::{
    plantuml::{
        IncludeResolver, InputOptions, InputPermissions, PlantUml, ResourceError, ResourceRequest,
        ResourceTarget, NOTATION,
    },
    rich_text::{Inline, Located, RichBlock, RichDocument, TextAsset, TextOrigin, TextStyle},
    sequence::{
        Endpoint, Event, EventId, EventKind, Message, Model, Participant, ParticipantKind,
        Presentation, Sequence,
    },
    Application, Block, Diagnostic, DiagnosticKind, Frontend, Origin, SourceFile,
};

const PAIRED: &str = include_str!("../../rich-text/portable.puml");
const MARKDOWN: &str = include_str!("../../rich-text/portable.markdown-sequence");
#[cfg(any(feature = "render", feature = "sequence-render"))]
const FONT: &[u8] = include_bytes!("../fixtures/m3/font/GolosText.ttf");
#[cfg(feature = "sequence-render")]
const MIXED: &str = include_str!("../../rich-text/mixed.puml");
const CHIP: &[u8] = include_bytes!("../../rich-text/chip.png");

struct MarkdownSequence;

impl Frontend for MarkdownSequence {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let start = 1;
        let text = source
            .text()
            .trim()
            .strip_prefix('"')
            .and_then(|text| text.strip_suffix('"'))
            .ok_or_else(|| Diagnostic::at("Expected a Markdown string", source.full_span()))?;
        let (before, tagged) = text.split_once('*').unwrap();
        let (inner, after) = tagged.split_once('*').unwrap();
        let located = |start, end, value| {
            let span = source.span(start..end).unwrap();
            Located {
                value,
                origins: vec![TextOrigin {
                    source: Some(span.clone()),
                    expanded: None,
                    origin: Origin::direct(span),
                }],
            }
        };
        let open = start + before.len();
        let end = open + 2 + inner.len();
        let inline = |text: &str, at| located(at, at + text.len(), Inline::Text(text.to_owned()));
        let rich = RichDocument {
            blocks: vec![Located::generated(RichBlock::Paragraph(vec![
                inline(before, start),
                located(
                    open,
                    end,
                    Inline::Styled {
                        style: TextStyle {
                            italic: Some(true),
                            ..TextStyle::default()
                        },
                        content: vec![inline(inner, open + 1)],
                    },
                ),
                inline(after, end),
            ]))],
        };
        let mut model = Model::default();
        for (alias, name) in [("A", "Café"), ("B", "Client")] {
            model.participants.push(Participant {
                alias: Some(alias.into()),
                name: name.into(),
                implicit: false,
                kind: ParticipantKind::Participant,
                origin: Origin::direct(source.full_span()),
            });
        }
        let event = EventId(0);
        use diagrs::sequence::{ArrowHead, LineStyle, ParticipantId};
        model.events.push(Event {
            branch: Model::ROOT,
            kind: EventKind::Message(Message {
                arrow_details: Default::default(),
                source: Endpoint::Participant(ParticipantId(0)),
                target: Endpoint::Participant(ParticipantId(1)),
                label: Some(rich.plain_text()),
                head: ArrowHead::Filled,
                line: LineStyle::Solid,
                changes: vec![],
                parallel: None,
            }),
            origin: Origin::direct(source.full_span()),
        });
        model.branches[Model::ROOT.0].events.push(event);
        let mut presentation = Presentation {
            density: diagrs::sequence::SequenceDensity::Compact,
            show_footboxes: true,
            ..Presentation::default()
        };
        presentation.rich_events.insert(event, rich);
        Ok(vec![
            Block::new::<Sequence>(source.full_span(), model).with_presentation(presentation)
        ])
    }
}

fn application() -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_frontend("markdown-sequence", MarkdownSequence);
    app.register_family::<Sequence>().unwrap();
    app
}

fn label(block: &Block) -> &RichDocument {
    &block.presentation::<Presentation>().unwrap().rich_events[&EventId(0)]
}

fn italic(document: &RichDocument) -> &Located<Inline> {
    let RichBlock::Paragraph(content) = &document.blocks[0].value else {
        panic!("Expected a paragraph")
    };
    content.iter().find(|node| matches!(&node.value, Inline::Styled { style, .. } if style.italic == Some(true))).unwrap()
}

#[test]
fn independent_frontends_share_content_and_keep_their_own_utf8_origins() {
    let app = application();
    for (notation, input, syntax) in [
        (NOTATION, PAIRED, "//Café//"),
        ("markdown-sequence", MARKDOWN, "*Café*"),
    ] {
        let source = SourceFile::new(format!("{notation}.diagram"), input);
        let blocks = app.analyze(notation, &source).unwrap();
        let block = &blocks[0];
        block.validate_strict().unwrap();
        let model = block.model::<Sequence>().unwrap();
        assert_eq!(model.participants.len(), 2);
        assert_eq!(model.participants[0].alias.as_deref(), Some("A"));
        assert_eq!(label(block).plain_text(), "Meet Café now");
        let text = italic(label(block));
        assert_eq!(
            source.slice(text.origins[0].source.as_ref().unwrap()),
            Some(syntax)
        );
        let Inline::Styled { content, .. } = &text.value else {
            unreachable!()
        };
        assert_eq!(
            source.slice(content[0].origins[0].source.as_ref().unwrap()),
            Some("Café")
        );
    }
}

#[test]
fn generated_fragments_keep_command_and_invocation_provenance() {
    let authored = SourceFile::new(
        "macro.puml",
        concat!(
            "@startuml\n!procedure $send($word)\nA -> B : Réponse // $word //\n!endprocedure\n",
            "participant A\nparticipant B\n$send(\"café\")\n@enduml\n",
        ),
    );
    let mut app = Application::new();
    app.register_family::<Sequence>().unwrap();
    app.register_frontend(
        NOTATION,
        PlantUml::with_options(
            diagrs::plantuml::BundledLibraries,
            InputOptions {
                permissions: InputPermissions {
                    macros_and_procedures: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        ),
    );
    let blocks = app.analyze(NOTATION, &authored).unwrap();
    blocks[0].validate_strict().unwrap();
    let fragment = italic(label(&blocks[0]));
    let location = &fragment.origins[0];
    assert!(location.source.is_none());
    assert!(location.expanded.is_some());
    assert_eq!(
        authored.slice(&location.origin.authored),
        Some("A -> B : Réponse // $word //")
    );
    assert_eq!(
        authored.slice(location.origin.location()),
        Some("$send(\"café\")")
    );
}

struct ImageResolver(std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl IncludeResolver for ImageResolver {
    fn resolve_image(
        &self,
        request: ResourceRequest<'_>,
        max_bytes: usize,
    ) -> Result<Vec<u8>, ResourceError> {
        let ResourceTarget::Url(name) = request.target else {
            panic!("Unexpected resource kind")
        };
        assert_eq!(name, "https://example.test/chip.png");
        assert!(max_bytes >= CHIP.len());
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(CHIP.to_vec())
    }

    fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        panic!("Only image snapshots are allowed");
    }
}

#[test]
fn image_grants_are_separate_from_links_and_literal_code() {
    let source = SourceFile::new("resource.puml", concat!(
        "@startuml\nparticipant A\nparticipant B\nA -> B : work\nnote over A, B\n",
        "|= Info |= Image |\n| [[https://example.test/guide Guide]] | <img:https://example.test/chip.png{scale=2}> |\n",
        "<code>\n<img:https://example.test/forbidden.png>\n</code>\nend note\n@enduml\n",
    ));
    for urls in [false, true] {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let frontend = PlantUml::with_options(
            ImageResolver(calls.clone()),
            InputOptions {
                permissions: InputPermissions {
                    urls,
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        let blocks = frontend.analyze(&source).unwrap();
        let block = &blocks[0];
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::Relaxed),
            usize::from(urls)
        );
        if urls {
            block.validate_strict().unwrap();
        } else {
            assert_eq!(block.diagnostics()[0].kind, DiagnosticKind::PolicyDenied);
            assert_eq!(
                source.slice(block.diagnostics()[0].source.as_ref().unwrap()),
                Some("<img:https://example.test/chip.png{scale=2}>")
            );
        }
        let note = &block
            .presentation::<Presentation>()
            .unwrap()
            .document
            .annotations[0];
        let RichBlock::Table(rows) = &note.rich.as_ref().unwrap().blocks[0].value else {
            panic!("expected table")
        };
        assert!(
            matches!(&rows[1].cells[0].content[0].value, Inline::Link { target, .. } if target == "https://example.test/guide")
        );
        let Inline::Asset(TextAsset::Image {
            snapshot, scale, ..
        }) = &rows[1].cells[1].content[0].value
        else {
            panic!("expected an image")
        };
        assert_eq!(*scale, 2.0);
        assert_eq!(
            snapshot.as_ref().map(|image| image.dimensions()),
            urls.then_some((8, 6))
        );
    }
}

#[cfg(feature = "sequence-render")]
mod render {
    use std::{
        collections::BTreeMap,
        sync::{Arc, Mutex},
    };

    use diagrs::{
        graphics::{
            Color, Font, FragmentPaint, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput,
            MeasuredText, OccurrenceId, Paint, Size,
        },
        sequence::presentation::{MeasuredEvent, MeasuredSequence, PlacedSequence, View},
        sequence_layout::SequenceLayout,
        svg::Svg,
        RenderOptions,
    };

    use super::*;

    #[derive(Clone, Default)]
    struct Recording(Arc<Mutex<Vec<(OccurrenceId, MeasuredText)>>>);

    impl LayoutEngine<MeasuredSequence, PlacedSequence> for Recording {
        fn place(
            &self,
            input: &MeasuredSequence,
            options: LayoutOptions,
        ) -> Result<LayoutOutput<PlacedSequence>, LayoutIssue> {
            let (id, label) = input
                .events
                .iter()
                .find_map(|(&id, event)| match event {
                    MeasuredEvent::Message(event) => Some((id, event.label.as_ref()?.clone())),
                    _ => None,
                })
                .unwrap();
            self.0.lock().unwrap().push((id, label));
            SequenceLayout.place(input, options)
        }

        fn label_widths(&self, placement: &PlacedSequence) -> BTreeMap<OccurrenceId, f64> {
            BTreeMap::from([(*placement.messages.keys().next().unwrap(), 112.0)])
        }
    }

    #[test]
    fn both_syntaxes_reach_the_same_public_presenter_and_layout() {
        let mut app = application();
        let mut pipeline = diagrs::sequence_pipeline(Font::new(FONT).unwrap());
        let observer = Recording::default();
        pipeline.register_engine("record", observer.clone());
        app.register_pipeline(pipeline).unwrap();
        for (notation, input) in [(NOTATION, PAIRED), ("markdown-sequence", MARKDOWN)] {
            let source = SourceFile::new(format!("{notation}.diagram"), input);
            let block = app.analyze(notation, &source).unwrap().pop().unwrap();
            let rendered = app.render(&block, Some("record"), &Svg).unwrap();
            let view = rendered.prepared.view::<View>().unwrap();
            assert!(view.association(view.event_id(EventId(0))).is_some());
            let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
            let xml = roxmltree::Document::parse(svg).unwrap();
            let titles: Vec<_> = xml
                .descendants()
                .filter(|node| node.has_tag_name("title"))
                .filter_map(|node| node.text())
                .collect();
            assert!(
                titles
                    .windows(3)
                    .any(|runs| runs == ["Meet ", "Café", " now"]),
                "{notation} preserves the rich message runs: {titles:?}"
            );
        }
        let observed = observer.0.lock().unwrap();
        assert_eq!(observed.len(), 4);
        assert_eq!(observed[1].0, observed[3].0);
        assert_eq!(observed[1].1.size, observed[3].1.size);
        for pair in observed.chunks_exact(2) {
            assert_eq!(pair[0].0, pair[1].0);
            assert_eq!(pair[0].1.size, pair[1].1.size);
            assert!(pair[0]
                .1
                .rich
                .iter()
                .any(|run| matches!(&run.paint, FragmentPaint::Text(line) if line.text == "Café")));
        }
    }

    #[test]
    fn mixed_fragments_are_styled_before_layout_then_remeasured_for_the_chosen_width() {
        let mut app = application();
        let mut pipeline = diagrs::sequence_pipeline(Font::new(FONT).unwrap());
        let observer = Recording::default();
        pipeline.register_engine("record", observer.clone());
        app.register_pipeline(pipeline).unwrap();
        let prepare = |input: &str, engine| {
            let source = SourceFile::new("mixed.puml", input);
            let block = app.analyze(NOTATION, &source).unwrap().pop().unwrap();
            block.validate_strict().unwrap();
            app.prepare(
                &block,
                RenderOptions {
                    engine,
                    ..Default::default()
                },
            )
            .unwrap()
        };
        let standard = prepare(MIXED, None);
        let constrained = prepare(MIXED, Some("record"));
        let larger = prepare(&MIXED.replace("size:24", "size:36"), Some("record"));
        let observed = observer.0.lock().unwrap();
        let id = observed[0].0;
        let find = |scene: &diagrs::Prepared| {
            scene
                .scene
                .items
                .iter()
                .find_map(|item| match &item.paint {
                    Paint::Text { text, .. }
                        if item.occurrence == Some(id) && !text.rich.is_empty() =>
                    {
                        Some(text.clone())
                    }
                    _ => None,
                })
                .unwrap()
        };
        let first = &observed[0].1;
        let painted = find(&constrained);
        assert_eq!(find(&standard).size, first.size);
        assert_eq!(painted, observed[1].1);
        assert!(first
            .rich
            .iter()
            .any(|run| run.foreground == Some(Color(255, 0, 0))
                && matches!(&run.paint, FragmentPaint::Text(line) if line.text == "large")));
        assert!(
            first
                .rich
                .iter()
                .filter(|run| matches!(run.paint, FragmentPaint::Stroke { .. }))
                .count()
                >= 3
        );
        assert!(painted.lines.len() > first.lines.len());
        assert!(painted.size.width <= 112.0, "{:?}", painted.size);
        assert!(find(&larger).size.height > painted.size.height);
        let Size { width, height } = painted.size;
        assert!(painted
            .rich
            .iter()
            .all(
                |run| run.bounds.origin.x + run.bounds.size.width <= width + 1e-8
                    && run.bounds.origin.y + run.bounds.size.height <= height + 1e-8
            ));
    }
}

#[test]
fn multiline_and_document_payloads_preserve_blocks_and_authored_ranges() {
    let source = SourceFile::new(
        "multiline.puml",
        include_str!("../../rich-text/multiline.puml"),
    );
    let frontend = PlantUml::default();
    let blocks = frontend.analyze(&source).unwrap();
    blocks[0].validate_strict().unwrap();
    let participant = diagrs::sequence::ParticipantId(0);
    let rich = &blocks[0]
        .presentation::<Presentation>()
        .unwrap()
        .rich_participants[&participant];
    let RichBlock::Heading { content, .. } = &rich.blocks[0].value else {
        panic!("Missing heading")
    };
    assert_eq!(
        source.slice(content[0].origins[0].source.as_ref().unwrap()),
        Some("Overview")
    );
    assert!(matches!(&rich.blocks[1].value, RichBlock::List(items) if items[1].depth == 1));
    assert_eq!(
        blocks[0].model::<Sequence>().unwrap().participants[0]
            .alias
            .as_deref(),
        Some("Publisher")
    );

    let source = SourceFile::new("text.puml", include_str!("../../rich-text/document.puml"));
    let blocks = frontend.analyze(&source).unwrap();
    blocks[0].validate_strict().unwrap();
    let document = &blocks[0]
        .presentation::<diagrs::structural::Presentation>()
        .unwrap()
        .document;
    let rich = document.annotations[0].rich.as_ref().unwrap();
    assert!(rich
        .blocks
        .iter()
        .any(|block| matches!(&block.value, RichBlock::Code(lines)
        if lines[0].value == "<color:red>text</color>")));
    assert!(rich
        .blocks
        .iter()
        .any(|block| matches!(&block.value, RichBlock::Tree(items)
        if items[0].depth == 0 && items[1].depth == 1)));
}

#[cfg(feature = "render")]
#[test]
fn table_note_measures_its_cells_assets_link_and_list_for_both_exports() {
    use diagrs::{
        graphics::{Color, Font, FragmentPaint, Item, Paint},
        png::Png,
        svg::Svg,
        RenderOptions,
    };
    use std::io::Cursor;
    struct LocalImage;
    impl IncludeResolver for LocalImage {
        fn resolve_image(
            &self,
            request: ResourceRequest<'_>,
            limit: usize,
        ) -> Result<Vec<u8>, ResourceError> {
            assert!(
                matches!(request.target, ResourceTarget::LocalFile(file) if file == std::path::Path::new("chip.png"))
            );
            assert!(limit >= CHIP.len());
            Ok(CHIP.to_vec())
        }
    }

    let source = SourceFile::new(
        "rich-component.puml",
        include_str!("../../rich-text/component.puml"),
    );
    let mut app = Application::new();
    app.register_frontend(
        NOTATION,
        PlantUml::with_options(
            LocalImage,
            InputOptions {
                permissions: InputPermissions {
                    local_files: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        ),
    );
    app.register_pipeline(diagrs::structural_pipeline(Font::new(FONT).unwrap()))
        .unwrap();
    app.register_exporter("svg", Svg);
    app.register_exporter("png", Png::default());
    let blocks = app.analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let prepared = app.prepare(&blocks[0], RenderOptions::default()).unwrap();

    fn labels(items: &[Item]) -> Vec<&diagrs::graphics::MeasuredText> {
        items
            .iter()
            .flat_map(|item| match &item.paint {
                Paint::Group { items, .. } => labels(items),
                Paint::Text { text, .. } => vec![text],
                _ => Vec::new(),
            })
            .collect()
    }
    let labels = labels(&prepared.scene.items);
    let note = labels
        .iter()
        .find(|label| {
            label.rich.iter().any(|fragment| {
        matches!(&fragment.paint, FragmentPaint::Image(image, _) if image.dimensions() == (8, 6))
    })
        })
        .unwrap();
    let find = |word| {
        note.rich.iter().find(|fragment| {
        matches!(&fragment.paint, FragmentPaint::Text(line) if line.text.trim() == word)
    }).unwrap().bounds
    };
    assert!(find("Evidence").origin.x > find("Item").origin.x);
    assert!(find("Ready").origin.y > find("Item").origin.y);
    assert!(find("Guide").origin.y > find("one").origin.y);
    assert!(find("Nested").origin.x > find("Entry point").origin.x);
    assert!(find("Child").origin.x > find("Parent").origin.x);
    assert!(
        note.rich
            .iter()
            .filter(|fragment| fragment.foreground == Some(Color(0, 0, 255))
                && matches!(fragment.paint, FragmentPaint::Stroke { .. }))
            .count()
            >= 2
    );

    use diagrs::graphics::PathCommand;
    let rule = |marker| {
        note.rich
            .iter()
            .find_map(|fragment| {
                let FragmentPaint::Stroke {
                    commands, width, ..
                } = &fragment.paint
                else {
                    return None;
                };
                fragment
                    .origins
                    .iter()
                    .any(|origin| {
                        origin
                            .source
                            .as_ref()
                            .and_then(|span| source.slice(span))
                            .is_some_and(|text| text == marker)
                    })
                    .then_some((
                        commands
                            .iter()
                            .filter(|command| matches!(command, PathCommand::Move(_)))
                            .count(),
                        *width,
                    ))
            })
            .unwrap()
    };
    assert_eq!(rule("--Single--"), (2, 1.0));
    assert_eq!(rule("==Double=="), (4, 1.0));
    assert_eq!(rule("__Heavy__"), (2, 0.5));
    assert!(rule("..Reviewed..").0 > 4);
    assert!(note
        .rich
        .iter()
        .filter(|fragment| matches!(fragment.paint, FragmentPaint::Fill(_)))
        .all(|fragment| fragment.origins.len() <= 1));
    let svg = app
        .export(&prepared.scene, "svg", &Default::default())
        .unwrap();
    let svg = roxmltree::Document::parse(str::from_utf8(&svg.bytes).unwrap()).unwrap();
    let link = svg
        .descendants()
        .find(|node| node.attribute("href") == Some("https://example.test/guide"))
        .unwrap();
    assert!(link
        .descendants()
        .any(|node| node.attribute("pointer-events") == Some("all")));
    assert!(svg.descendants().any(|node| node.has_tag_name("image")
        && node.attribute("width") == Some("16")
        && node.attribute("height") == Some("12")));

    let artifact = app
        .export(&prepared.scene, "png", &Default::default())
        .unwrap();
    let mut png = png::Decoder::new(Cursor::new(artifact.bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; png.output_buffer_size().unwrap()];
    let info = png.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let pixels = &pixels[..info.buffer_size()];
    for expected in [[194, 27, 154, 255], [144, 238, 144, 255], [0, 76, 158, 255]] {
        assert!(
            pixels.chunks_exact(4).any(|pixel| pixel == expected),
            "No pixels for {expected:?}"
        );
    }
    // A one-pixel table border crosses fractional coordinates in the rasterizer.
    assert!(pixels
        .chunks_exact(4)
        .any(|pixel| pixel[2] >= 235 && pixel[0] < 180 && pixel[1] < 180));
}

#[cfg(all(feature = "render", feature = "sequence-render"))]
#[test]
fn rich_runs_paint_only_authored_backgrounds_and_bold_glyphs_over_colored_material() {
    use diagrs::{
        graphics::{Color, Font, FragmentPaint, Item, MeasuredText, Paint, Point},
        png::Png,
        svg::Svg,
        RenderOptions,
    };
    use std::io::Cursor;

    let font = Font::new(FONT).unwrap();
    let mut app = application();
    app.register_pipeline(diagrs::structural_pipeline(font.clone()))
        .unwrap();
    app.register_pipeline(diagrs::sequence_pipeline(font.clone()))
        .unwrap();
    app.register_exporter("svg", Svg);
    app.register_exporter("png", Png::default());
    let source = SourceFile::new(
        "background.puml",
        include_str!("../../rich-text/background.puml"),
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();

    fn rich_labels(items: &[Item], offset: Point) -> Vec<(Point, &MeasuredText)> {
        items
            .iter()
            .flat_map(|item| match &item.paint {
                Paint::Group {
                    items,
                    offset: nested,
                    ..
                } => rich_labels(items, offset.offset(*nested)),
                Paint::Text { origin, text, .. } if !text.rich.is_empty() => {
                    vec![(offset.offset(*origin), text)]
                }
                _ => Vec::new(),
            })
            .collect()
    }

    for (index, block) in blocks.iter().enumerate() {
        block.validate_strict().unwrap();
        let prepared = app.prepare(block, RenderOptions::default()).unwrap();
        let svg = app
            .export(&prepared.scene, "svg", &Default::default())
            .unwrap();
        let xml = roxmltree::Document::parse(str::from_utf8(&svg.bytes).unwrap()).unwrap();
        assert_eq!(
            xml.descendants()
                .filter(|n| n.has_tag_name("rect") && n.attribute("fill") == Some("#ffa500"))
                .count(),
            if index == 0 { 2 } else { 1 }
        );

        let artifact = app
            .export(&prepared.scene, "png", &Default::default())
            .unwrap();
        let mut png = png::Decoder::new(Cursor::new(artifact.bytes))
            .read_info()
            .unwrap();
        let mut rgba = vec![0; png.output_buffer_size().unwrap()];
        let image = png.next_frame(&mut rgba).unwrap();

        let labels = rich_labels(&prepared.scene.items, Point::default());
        let mut checked = 0;
        for (origin, text) in labels {
            let find = |word| {
                text.rich.iter().find(|fragment|
                matches!(&fragment.paint, FragmentPaint::Text(line) if line.text.trim() == word))
            };
            let Some(plain) = find("plain") else { continue };
            let marked = find("marked").unwrap();
            let (keyword, size, background) = if index == 1 {
                ("post", 13.0, [255, 255, 255, 255])
            } else if find("Billing").is_some() {
                ("Billing", 14.0, [173, 216, 230, 255])
            } else {
                ("post", 14.0, [255, 249, 218, 255])
            };
            let bold = find(keyword).unwrap();
            let FragmentPaint::Text(line) = &bold.paint else {
                unreachable!()
            };
            assert_ne!(
                line.outline,
                font.measure(keyword, size, f64::INFINITY).lines[0].outline
            );
            let fills: Vec<_> = text
                .rich
                .iter()
                .filter(|run| matches!(run.paint, FragmentPaint::Fill(_)))
                .collect();
            assert_eq!(fills.len(), 1);
            assert_eq!(fills[0].paint, FragmentPaint::Fill(Color(255, 165, 0)));
            assert_eq!(fills[0].bounds, marked.bounds);

            for (fragment, expected) in [
                (plain, background),
                (marked, [255, 165, 0, 255]),
                (bold, background),
            ] {
                let top = origin.offset(fragment.bounds.origin);
                let x = (top.x + 2.0).ceil() as usize;
                let y = (top.y + 1.0).ceil() as usize;
                let pixel = 4 * (y * image.width as usize + x);
                assert_eq!(
                    &rgba[pixel..pixel + 4],
                    &expected,
                    "{keyword} fragment origin {top:?}"
                );
            }
            checked += 1;
        }
        assert_eq!(checked, if index == 0 { 2 } else { 1 });
    }
}

#[test]
fn pinned_icon_catalogs_are_offline_and_do_not_create_family_objects() {
    for command in [
        "emoji 26",
        "emoji 27",
        "emoji 1f3",
        "emoji 1f4",
        "emoji 1f5",
        "emoji 1f6",
        "emoji 1f9",
        "listopeniconic",
        "openiconic wifi",
    ] {
        let source = SourceFile::new("catalog.puml", format!("@startuml\n{command}\n@enduml\n"));
        let blocks = PlantUml::new(ImageResolver(Default::default()))
            .analyze(&source)
            .unwrap();
        blocks[0].validate_strict().unwrap();
        assert!(blocks[0]
            .model::<diagrs::structural::Structural>()
            .unwrap()
            .elements()
            .is_empty());
        let presentation = blocks[0]
            .presentation::<diagrs::structural::Presentation>()
            .unwrap();
        let rich = presentation.document.annotations[0].rich.as_ref().unwrap();
        let RichBlock::Table(rows) = &rich.blocks[1].value else {
            panic!("Expected catalog table")
        };
        assert!(
            rows.len()
                >= if command.starts_with("openiconic ") {
                    1
                } else {
                    6
                }
        );
        let icon = &rows[0].cells[0].content[0];
        assert!(matches!(icon.value, Inline::Asset(TextAsset::Icon { .. })));
        assert_eq!(
            source.slice(icon.origins[0].source.as_ref().unwrap()),
            Some(command)
        );
    }
}

#[test]
fn single_line_bracket_label_points_to_its_payload() {
    let source = SourceFile::new(
        "one-line.puml",
        "@startuml\nparticipant P [\n**Pay**\n]\n@enduml\n",
    );
    let blocks = PlantUml::default().analyze(&source).unwrap();
    blocks[0].validate_strict().unwrap();
    let data = blocks[0].presentation::<Presentation>().unwrap();
    let rich = &data.rich_participants[&diagrs::sequence::ParticipantId(0)];
    let RichBlock::Paragraph(content) = &rich.blocks[0].value else {
        panic!("Expected a paragraph")
    };
    assert_eq!(
        source.slice(content[0].origins[0].source.as_ref().unwrap()),
        Some("**Pay**")
    );
}

#[cfg(feature = "render")]
#[test]
fn rich_notes_and_object_links_keep_all_destinations_and_effective_text() {
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_pipeline(diagrs::structural_pipeline(
        diagrs::graphics::Font::new(FONT).unwrap(),
    ))
    .unwrap();
    let source = SourceFile::new(
        "linked-label.puml",
        include_str!("../../rich-text/linked-card.puml"),
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let rendered = app.render(&blocks[0], None, &diagrs::svg::Svg).unwrap();
    let xml =
        roxmltree::Document::parse(str::from_utf8(&rendered.artifact.bytes).unwrap()).unwrap();
    let anchors: Vec<_> = xml.descendants().filter(|n| n.has_tag_name("a")).collect();
    assert_eq!(anchors.len(), 3);
    let card = anchors
        .iter()
        .find(|node| node.attribute("href") == Some("https://example.test/frame"))
        .unwrap();
    assert!(card.children().any(|node| node.has_tag_name("rect")
        && node
            .attribute("fill")
            .is_some_and(|fill| fill != "transparent")));

    for address in ["frame", "inline", "note"] {
        let target = format!("https://example.test/{address}");
        let link = anchors
            .iter()
            .find(|node| node.attribute("href") == Some(target.as_str()))
            .unwrap();
        assert!(!link.ancestors().skip(1).any(|node| node.has_tag_name("a")));
        assert!(link
            .descendants()
            .any(|node| node.attribute("pointer-events") == Some("all")));
    }
    assert!(xml
        .descendants()
        .any(|node| node.has_tag_name("title") && node.text() == Some("∞")));
}

#[cfg(feature = "render")]
#[test]
fn styled_card_centers_lines_without_separating_their_runs() {
    use diagrs::{
        graphics::{Font, FragmentPaint, Presenter},
        structural::presentation::{LabelContent, StructuralPresenter, View},
        RenderOptions,
    };
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    let font = Font::new(FONT).unwrap();
    app.register_pipeline(diagrs::structural_pipeline(font.clone()))
        .unwrap();
    let source = SourceFile::new(
        "card.puml",
        r#"@startuml
component "**Short** //line//\nThis second line is longer" as A
@enduml"#,
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let prepared = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    let measured = StructuralPresenter::new(font).measure(prepared.view::<View>().unwrap());
    let LabelContent::Text(text, _) = &measured.nodes[0].labels[0].content else {
        panic!("Missing rich label")
    };
    let [first, second] = text.lines.as_slice() else {
        panic!("Expected two centered lines")
    };
    assert!(first.width < second.width);
    let mut runs = text
        .rich
        .iter()
        .filter(|fragment| matches!(fragment.paint, FragmentPaint::Text(_)));
    let bold = runs.next().unwrap();
    assert!((bold.bounds.origin.x - (second.width - first.width) / 2.0).abs() < 1e-8);
    let space = runs.next().unwrap();
    let italic = runs.next().unwrap();
    assert!(
        (italic.bounds.origin.x
            - bold.bounds.origin.x
            - bold.bounds.size.width
            - space.bounds.size.width)
            .abs()
            < 1e-8
    );
}

#[cfg(feature = "sequence-render")]
#[test]
fn compact_sequence_reuses_styled_footboxes_and_places_rich_guards_beside_tabs() {
    use diagrs::{
        graphics::{Font, Paint},
        sequence::presentation::PlacedSequence,
        svg::Svg,
    };

    let mut app = application();
    app.register_pipeline(diagrs::sequence_pipeline(Font::new(FONT).unwrap()))
        .unwrap();
    let source = SourceFile::new(
        "compact.puml",
        r#"@startuml
participant Client
participant "**Billing** [[https://example.test/card Help]]" as S
alt **Charge** //card//
Client -> S ++ : **post** <size:24>approved</size>
S -> S : **self**
S --> Client -- : done
end
@enduml"#,
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let rendered = app.render(&blocks[0], None, &Svg).unwrap();
    let placed = rendered.prepared.placement::<PlacedSequence>().unwrap();
    let (guard_id, guard) = placed
        .branches
        .iter()
        .find(|(_, branch)| branch.operator_tab.is_some())
        .unwrap();
    let tab = guard.operator_tab.unwrap();
    assert!(guard.label.unwrap().x > tab.origin.x + tab.size.width);
    assert!(rendered
        .prepared
        .scene
        .items
        .iter()
        .any(|item| matches!(&item.paint,
            Paint::Text { text, .. }
            if item.occurrence == Some(*guard_id) && !text.rich.is_empty()
                && text.lines[0].text == "[Charge card]"
        )));
    let billing = &placed.participants[&diagrs::graphics::OccurrenceId(1)];
    assert_eq!(billing.footbox.unwrap().size, billing.header.size);
    let svg =
        roxmltree::Document::parse(str::from_utf8(&rendered.artifact.bytes).unwrap()).unwrap();
    let repeated_links = svg
        .descendants()
        .filter(|node| node.attribute("href") == Some("https://example.test/card"))
        .count();
    assert_eq!(repeated_links, 2);
}

#[test]
fn shared_code_runs_keep_markup_literal_in_analysis() {
    use diagrs::{plantuml::Document, structural::Presentation, TextReferenceKind};

    let source = SourceFile::new(
        "literal-code.puml",
        include_str!("../../rich-text/literal-code.puml"),
    );
    let blocks = PlantUml::default().analyze(&source).unwrap();
    assert_eq!(Document::scan(&source).blocks().len(), 2);
    for block in blocks {
        block.validate_strict().unwrap();
        let doc = &block.presentation::<Presentation>().unwrap().document;
        let [annotation] = doc.annotations.as_slice() else {
            panic!("Expected one rich annotation");
        };
        let code = annotation
            .rich
            .as_ref()
            .unwrap()
            .blocks
            .iter()
            .find_map(|block| match &block.value {
                RichBlock::Code(lines) => Some(lines),
                _ => None,
            })
            .unwrap();
        let literal =
            "**literal** <$unused> [[https://example.test/inside Code]] <img:missing.png>";
        assert_eq!(code[0].value, format!("  {literal}"));
        assert_eq!(code[1].value, "");
        assert_eq!(code[2].value, "    second");
        assert!(annotation
            .display
            .contains(&format!("  {literal}\n\n    second")));
        assert_eq!(
            source
                .slice(code[0].origins[0].source.as_ref().unwrap())
                .map(str::trim_start),
            Some(literal)
        );
        assert_eq!(annotation.links.len(), 1);
        assert_eq!(
            annotation.links[0].link.destination,
            "https://example.test/outside"
        );
        let mapped = annotation.links[0].range.clone();
        assert_eq!(&annotation.display[mapped], "Outside");
        assert!(doc.references.iter().any(|reference| {
            matches!(&reference.kind, TextReferenceKind::Link { target, .. } if target == "https://example.test/outside")
                && source.slice(reference.source.as_ref().unwrap())
                    == Some("[[https://example.test/outside Outside]]")
        }));
        assert!(!doc.references.iter().any(|reference| {
            reference.authored.contains("inside")
                || matches!(&reference.kind, TextReferenceKind::Sprite { name } if name == "unused")
        }));
    }
}

#[test]
fn standalone_creole_includes_share_permissions_recovery_and_literal_origins() {
    use diagrs::structural::Presentation;

    const TEXT: &str = include_str!("../../rich-text/standalone-literal.txt");
    const FILE: &str = "standalone-literal.txt";
    const URL: &str = "https://example.test/standalone-literal.txt";
    struct Snapshot {
        local: bool,
        urls: bool,
    }

    impl IncludeResolver for Snapshot {
        fn resolve_resource(
            &self,
            request: ResourceRequest<'_>,
        ) -> Result<SourceFile, ResourceError> {
            assert!(self.local, "Ungranted local file request");
            let path = std::path::Path::new(FILE);
            assert!(matches!(request.target, ResourceTarget::LocalFile(file) if file == path));
            Ok(SourceFile::new(path, TEXT))
        }

        fn resolve_url(
            &self,
            request: ResourceRequest<'_>,
            max_bytes: usize,
        ) -> Option<Result<SourceFile, diagrs::plantuml::UrlResourceError>> {
            assert!(self.urls, "Ungranted URL request");
            assert!(matches!(request.target, ResourceTarget::Url(url) if url == URL));
            assert!(max_bytes >= TEXT.len());
            Some(Ok(SourceFile::new(URL, TEXT)))
        }

        fn resolve_image(
            &self,
            _: ResourceRequest<'_>,
            _: usize,
        ) -> Result<Vec<u8>, ResourceError> {
            panic!("Image syntax in literal code must not request an image");
        }
    }

    let fixture = include_str!("../../rich-text/standalone-comments.puml");
    let source = SourceFile::new(
        "standalone-comments.puml",
        fixture.replace(
            "!include standalone-literal.txt",
            &format!("!include {FILE}\n!includeurl {URL}"),
        ),
    );
    for (local, urls) in [(false, false), (true, false), (false, true), (true, true)] {
        let options = InputOptions {
            permissions: InputPermissions {
                local_files: local,
                urls,
                ..InputPermissions::default()
            },
            ..InputOptions::default()
        };
        let block = PlantUml::with_options(Snapshot { local, urls }, options)
            .analyze(&source)
            .unwrap()
            .remove(0);
        let doc = &block.presentation::<Presentation>().unwrap().document;
        assert!(doc.references.is_empty());
        assert!(doc.annotations[0].links.is_empty());
        let rich = doc.annotations[0].rich.as_ref().unwrap();
        let RichBlock::Code(code) = &rich.blocks[2].value else {
            panic!("Expected a literal code block");
        };
        assert_eq!(code[0].value, "code /' inline '/ tail");
        let plain = rich.plain_text();
        let mut visible = plain.lines().map(str::trim_end);
        assert_eq!(visible.next(), Some("Before /' inline '/ After"));
        assert_eq!(visible.next(), Some("After a comment"));
        assert_eq!(visible.next_back(), Some("!literal text"));
        let mut lines = code[1..].iter();
        let mut diagnostics = block.diagnostics().iter();
        for (allowed, path, directive) in [(local, FILE, "!include"), (urls, URL, "!includeurl")] {
            let site = format!("{directive} {path}");
            if allowed {
                let line = lines.next().unwrap();
                assert_eq!(line.value, TEXT.trim_end());
                let origin = &line.origins[0];
                assert_eq!(
                    origin.source.as_ref().unwrap().path(),
                    std::path::Path::new(path)
                );
                assert_eq!(
                    source.slice(&origin.origin.includes[0]),
                    Some(site.as_str())
                );
            } else {
                let diagnostic = diagnostics.next().unwrap();
                assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
                assert_eq!(
                    source.slice(diagnostic.source.as_ref().unwrap()),
                    Some(site.as_str())
                );
            }
        }
        assert!(lines.next().is_none());
        assert!(diagnostics.next().is_none());
    }
}

#[test]
fn standalone_creole_leaves_resources_inside_unsupported_control_blocks_inert() {
    use diagrs::structural::Presentation;

    struct NoReads;
    impl IncludeResolver for NoReads {
        fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
            panic!("Standalone Creole dispatched a read from an unevaluated TIM block");
        }
    }

    let source = SourceFile::new(
        "standalone-conditional.puml",
        "@startcreole\nBefore\n  !if (0)\n !while (0)\n!include inactive.txt\n!endwhile\n\
         !else\n!includeurl https://example.test/inactive.txt\n  !endif\nAfter\n@endcreole\n",
    );
    let options = InputOptions {
        permissions: InputPermissions {
            local_files: true,
            urls: true,
            conditionals: true,
            loops: true,
            ..InputPermissions::default()
        },
        ..InputOptions::default()
    };
    let block = PlantUml::with_options(NoReads, options)
        .analyze(&source)
        .unwrap()
        .remove(0);
    let [diagnostic] = block.diagnostics() else {
        panic!("Expected a located standalone TIM diagnostic");
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("  !if (0)")
    );
    let doc = &block.presentation::<Presentation>().unwrap().document;
    assert_eq!(doc.annotations[0].display, "Before\nAfter");

    let source = SourceFile::new(
        "standalone-lexical.puml",
        "@startcreole\nHeader\\\n!include continued.txt\n\u{a0}/'\n!include commented.txt\n'/\n\u{2003}!include literal.txt\nTail\n@endcreole\n",
    );
    let block = PlantUml::with_options(NoReads, options)
        .analyze(&source)
        .unwrap()
        .remove(0);
    block.validate_strict().unwrap();
    let doc = &block.presentation::<Presentation>().unwrap().document;
    assert_eq!(
        doc.annotations[0].display,
        "Header!include continued.txt\n\u{2003}!include literal.txt\nTail"
    );
}
