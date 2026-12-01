use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use diagrs::{
    plantuml::{
        IncludeResolver, InputOptions, InputPermissions, PlantUml, ResourceError, ResourceRequest,
        ResourceTarget,
    },
    rich_text::{ImageAlignment, Inline, Inlines, RichBlock, TextAsset},
    sequence::Presentation,
    DiagnosticKind, Frontend, SourceFile,
};

const JPEG: &[u8] = include_bytes!("../../rich-text/chip.jpg");
const GIF: &[u8] = include_bytes!("../../rich-text/chip.gif");
#[cfg(feature = "render")]
const FONT: &[u8] = include_bytes!("../fixtures/m3/font/GolosText.ttf");

#[derive(Clone, Default)]
struct Snapshots(Arc<Mutex<Vec<String>>>);

impl IncludeResolver for Snapshots {
    fn resolve_image(
        &self,
        request: ResourceRequest<'_>,
        limit: usize,
    ) -> Result<Vec<u8>, ResourceError> {
        let (target, bytes) = match request.target {
            ResourceTarget::LocalFile(file) if file == Path::new("chip.jpg") => ("chip.jpg", JPEG),
            ResourceTarget::LocalFile(file) if file == Path::new("chip.gif") => ("chip.gif", GIF),
            ResourceTarget::Url("https://example.test/chip.gif") => {
                ("https://example.test/chip.gif", GIF)
            }
            ResourceTarget::LocalFile(file) if file == Path::new("oversize.gif") => {
                let mut bytes = GIF.to_vec();
                bytes[6..8].copy_from_slice(&5000u16.to_le_bytes());
                self.0.lock().unwrap().push("oversize.gif".into());
                return Ok(bytes);
            }
            target => panic!("Unexpected image request {target:?}"),
        };
        assert_eq!(request.site.path(), Path::new("inventory.puml"));
        assert!(limit >= bytes.len());
        self.0.lock().unwrap().push(target.into());
        Ok(bytes.to_vec())
    }

    fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        panic!("Navigation and embedded imagery must not perform an include");
    }
}

fn images(content: &Inlines) -> Vec<&TextAsset> {
    content
        .iter()
        .filter_map(|node| match &node.value {
            Inline::Asset(asset @ TextAsset::Image { .. }) => Some(asset),
            _ => None,
        })
        .collect()
}

#[test]
fn raster_types_need_their_own_permission_and_keep_authored_attributes() {
    let source = SourceFile::new(
        "inventory.puml",
        concat!(
            "@startuml\nA -> B : read\nnote over A, B\n",
            "<img vspace='2' src = \"chip.jpg\" valign=middle> ",
            "<img:https://example.test/chip.gif{scale=2}> ",
            "[[https://example.test/guide Guide]] <img valign=top>\nend note\n@enduml\n",
        ),
    );
    for (local_files, urls) in [(false, false), (true, false), (false, true), (true, true)] {
        let resolver = Snapshots::default();
        let frontend = PlantUml::with_options(
            resolver.clone(),
            InputOptions {
                permissions: InputPermissions {
                    local_files,
                    urls,
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        let blocks = frontend.analyze(&source).unwrap();
        let block = &blocks[0];
        let note = &block
            .presentation::<Presentation>()
            .unwrap()
            .document
            .annotations[0];
        let RichBlock::Paragraph(content) = &note.rich.as_ref().unwrap().blocks[0].value else {
            panic!("Expected an image and a link in one paragraph");
        };
        assert!(content.iter().any(|node| matches!(
            &node.value,
            Inline::Link { target, .. } if target == "https://example.test/guide"
        )));
        let images = images(content);
        assert_eq!(images.len(), 2);
        let mut allowed_targets = Vec::new();
        for (index, (permitted, image)) in [local_files, urls].into_iter().zip(images).enumerate() {
            let TextAsset::Image {
                target,
                snapshot,
                scale,
                placement,
            } = image
            else {
                unreachable!()
            };
            assert_eq!(
                (*scale, placement.alignment, placement.vertical_padding),
                if index == 0 {
                    (1.0, ImageAlignment::Middle, 2)
                } else {
                    (2.0, ImageAlignment::Baseline, 0)
                }
            );
            if permitted {
                allowed_targets.push(target.clone());
                let image = snapshot.as_ref().unwrap();
                assert_eq!(image.dimensions(), (8, 6));
                assert!(image.bytes().starts_with(b"\x89PNG\r\n\x1a\n"));
            } else {
                assert!(snapshot.is_none());
            }
        }
        assert_eq!(*resolver.0.lock().unwrap(), allowed_targets);
        let denied: Vec<_> = block
            .diagnostics()
            .iter()
            .map(|diagnostic| {
                assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
                source.slice(diagnostic.source.as_ref().unwrap()).unwrap()
            })
            .collect();
        let denied_expected: Vec<_> = [
            (
                !local_files,
                "<img vspace='2' src = \"chip.jpg\" valign=middle>",
            ),
            (!urls, "<img:https://example.test/chip.gif{scale=2}>"),
        ]
        .into_iter()
        .filter_map(|(denied, markup)| denied.then_some(markup))
        .collect();
        assert_eq!(denied, denied_expected);
    }
}

#[test]
fn bounded_raster_and_compressed_sprite_failures_preserve_later_content() {
    let source = SourceFile::new(
        "inventory.puml",
        concat!(
            "@startuml\nsprite $bad [8x4/16z] !!!!!\n",
            "sprite $huge [9999x9999/4z] AAAA\n",
            "A -> B : <img:oversize.gif> **sibling**\n@enduml\n",
            include_str!("../../rich-text/resources.puml"),
        ),
    );
    let resolver = Snapshots::default();
    let frontend = PlantUml::with_options(
        resolver,
        InputOptions {
            permissions: InputPermissions {
                local_files: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let blocks = frontend.analyze(&source).unwrap();
    assert_eq!(blocks.len(), 2);
    let diagnostics = blocks[0].diagnostics();
    assert_eq!(diagnostics.len(), 3);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Unsupported);
    assert_eq!(diagnostics[1].kind, DiagnosticKind::ExpansionLimit);
    assert_eq!(diagnostics[2].kind, DiagnosticKind::ExpansionLimit);
    assert_eq!(
        source.slice(diagnostics[2].source.as_ref().unwrap()),
        Some("<img:oversize.gif>")
    );
    let data = blocks[0].presentation::<Presentation>().unwrap();
    assert!(data
        .rich_events
        .values()
        .next()
        .unwrap()
        .plain_text()
        .contains("sibling"));

    blocks[1].validate_strict().unwrap();
    let sprites = &blocks[1]
        .presentation::<Presentation>()
        .unwrap()
        .document
        .sprites;
    assert_eq!(sprites.len(), 3);
    for (sprite, levels) in sprites.iter().zip([16, 8, 4]) {
        let pixels = sprite.pixels().unwrap();
        assert_eq!(pixels.dimensions(), (8, 4));
        assert_eq!(pixels.levels(), levels);
        for (row, samples) in pixels.rows().enumerate() {
            for (column, sample) in samples.iter().enumerate() {
                assert_eq!(usize::from(*sample), (row + column) % usize::from(levels));
            }
        }
        assert!(source
            .slice(&sprite.origin.authored)
            .unwrap()
            .contains(&format!("/{levels}z]")));
    }
}

#[test]
fn formatting_permutations_preserve_runs_before_layout() {
    let source = SourceFile::new(
        "formatting.puml",
        concat!(
            "@startuml\nA -> B : ~___underlined__\n",
            "A -> B : <font color = \"blue\" size = \"20\">Combined</font>\n",
            "A -> B : <font color=red><font color=blue>inside</font> outside</font>\n",
            "A -> B : <b>First <i>Second</b> Third</i>\n",
            "A -> B : **after**\n@enduml\n",
        ),
    );
    let blocks = PlantUml::default().analyze(&source).unwrap();
    let data = blocks[0].presentation::<Presentation>().unwrap();
    let labels: Vec<_> = data.rich_events.values().collect();
    assert_eq!(labels[0].plain_text(), "_underlined");
    assert_eq!(labels[2].plain_text(), "inside outside</font>");
    assert_eq!(labels[3].plain_text(), "First Second Third</i>");
    let RichBlock::Paragraph(runs) = &labels[1].blocks[0].value else {
        panic!("Expected a paragraph");
    };
    let Inline::Styled { style, .. } = &runs[0].value else {
        panic!("Expected a styled span");
    };
    assert_eq!(style.size, Some(20.0));
    assert_eq!(style.foreground, Some([0, 0, 255]));
    assert_eq!(
        source.slice(runs[0].origins[0].source.as_ref().unwrap()),
        Some("<font color = \"blue\" size = \"20\">Combined</font>")
    );
    assert_eq!(labels[4].plain_text(), "after");
}

#[test]
fn compressed_sprite_preserves_portable_syntax() {
    use diagrs::{
        inspection::{
            InspectionVersion::{V1, V2},
            InspectionView, SCHEMA, SCHEMA_V2,
        },
        plantuml::NOTATION,
        sequence::Sequence,
        Application,
    };

    let source = SourceFile::new(
        "resources.puml",
        include_str!("../../rich-text/resources.puml"),
    );
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    for (version, schema) in [(V1, SCHEMA), (V2, SCHEMA_V2)] {
        let inspection = app
            .inspect_versioned(NOTATION, &source, InspectionView::Ast, version)
            .unwrap();
        let value = serde_json::to_value(inspection).unwrap();
        jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap())
            .unwrap()
            .validate(&value)
            .unwrap();
        let block = &value["blocks"][0];
        let sprite = &block["data"]["nodes"][0];
        let declaration = "sprite $badge [8x4/16z] Os1aOcPXPME7KXnGYXDASG4";
        assert_eq!(sprite["text"], declaration);
        let range = &sprite["origin"]["authored"];
        assert_eq!(range["source_id"], "resources.puml");
        let start = range["start"].as_u64().unwrap() as usize;
        let end = range["end"].as_u64().unwrap() as usize;
        assert_eq!(&source.text()[start..end], declaration);
        if version == V2 {
            assert_eq!(block["projection"]["status"], "available");
            assert_eq!(
                sprite["syntax"]["command"],
                serde_json::json!({"kind": "sprite", "name": "badge", "format": "8x4/16z"})
            );
        } else {
            assert_eq!(sprite["syntax"]["kind"], "recovery");
        }
    }
}

#[cfg(feature = "render")]
#[test]
fn legacy_image_padding_is_reserved_before_layout() {
    use diagrs::{
        graphics::{Font, FragmentPaint},
        rich_text::TextStyle,
        structural::Presentation,
    };

    let font = Font::new(FONT).unwrap();
    let frontend = PlantUml::with_options(
        Snapshots::default(),
        InputOptions {
            permissions: InputPermissions {
                local_files: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let measure = |padding| {
        let source = SourceFile::new(
            "inventory.puml",
            format!("@startcreole\n<img src=chip.jpg valign=top vspace={padding}>\n@endcreole\n"),
        );
        let blocks = frontend.analyze(&source).unwrap();
        blocks[0].validate_strict().unwrap();
        let data = blocks[0].presentation::<Presentation>().unwrap();
        font.measure_rich(
            data.document.annotations[0].rich.as_ref().unwrap(),
            14.0,
            f64::INFINITY,
            &TextStyle::default(),
            &[],
        )
    };
    let unpadded = measure(0);
    let padded = measure(12);
    let image = padded
        .rich
        .iter()
        .find(|fragment| matches!(fragment.paint, FragmentPaint::Image(_, _)))
        .unwrap();
    assert_eq!(image.bounds.origin.y, 12.0);
    assert_eq!(image.bounds.size.height, 6.0);
    assert_eq!(padded.size.height, 30.0);
    assert_eq!(padded.size.width, unpadded.size.width);
    assert!(padded.size.height > unpadded.size.height);
}

#[cfg(feature = "render")]
#[test]
fn formatted_rectangle_paints_a_compressed_sprite_with_a_hyphen_and_dot() {
    use diagrs::{
        graphics::{Font, Paint},
        plantuml::NOTATION,
        Application, RenderOptions,
    };

    let source = SourceFile::new(
        "sprite-card.puml",
        concat!(
            "@startuml\nsprite $a-b.tag [8x4/16z] Os1aOcPXPME7KXnGYXDASG4\n",
            "rectangle \"== Title\\n<$a-b.tag>\" as X\n@enduml\n",
        ),
    );
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_pipeline(diagrs::structural_pipeline(Font::new(FONT).unwrap()))
        .unwrap();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let prepared = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    assert!(prepared.scene.items.iter().any(|item| matches!(
        &item.paint,
        Paint::Group { items, .. } if items.iter().any(|sprite| matches!(
            sprite.paint, Paint::Path { fill: Some(_), stroke: None, .. }
        ))
    )));
}

#[test]
fn literal_emoji_preserve_original_graphemes_and_origins_without_resources() {
    let source = SourceFile::new(
        "emoji.puml",
        "@startuml\nA -> B : ⚙︎ 👩‍💻 ꯍ **⚙️** ⏱️ [[https://example.test/guide **🌱**]]\n@enduml",
    );
    let snapshots = Snapshots::default();
    let frontend = PlantUml::with_options(snapshots.clone(), InputOptions::default());
    let blocks = frontend.analyze(&source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    assert!(snapshots.0.lock().unwrap().is_empty());
    let data = block.presentation::<Presentation>().unwrap();
    let label = data.rich_events.values().next().unwrap();
    assert_eq!(label.plain_text(), "⚙︎ 👩‍💻 ꯍ ⚙️ ⏱️ **🌱**");
    let RichBlock::Paragraph(content) = &label.blocks[0].value else {
        panic!("Expected a paragraph");
    };
    assert!(matches!(&content[0].value, Inline::Text(text) if text == "⚙︎ 👩‍💻 ꯍ "));
    let Inline::Styled { content: gear, .. } = &content[1].value else {
        panic!("Expected strong emphasis");
    };
    for (node, expected, mime) in [
        (&gear[0], "⚙️", "image/png"),
        (&content[3], "⏱️", "image/svg+xml"),
    ] {
        assert!(
            matches!(&node.value, Inline::Glyph { text, fallback, prefer_image: true }
            if text == expected && fallback.mime_type() == mime)
        );
        assert_eq!(
            source.slice(node.origins[0].source.as_ref().unwrap()),
            Some(expected)
        );
    }
    let Inline::Link { content, .. } = &content[5].value else {
        panic!("Expected a link label");
    };
    assert!(matches!(&content[0].value, Inline::Text(text) if text == "**"));
    assert!(matches!(&content[1].value, Inline::Glyph { text, .. } if text == "🌱"));
    assert_eq!(
        source.slice(content[1].origins[0].source.as_ref().unwrap()),
        Some("🌱")
    );
}

#[cfg(feature = "render")]
#[test]
fn measured_glyph_fallback_keeps_native_outlines_and_respects_effective_size() {
    use diagrs::{
        graphics::{Font, FragmentPaint},
        rich_text::{ImageSnapshot, Located, RichDocument, TextStyle},
    };
    let font = Font::new(FONT).unwrap();
    let image = ImageSnapshot::png(include_bytes!("../../rich-text/chip.png").as_slice(), 8, 6);
    let glyph = |text: &str| {
        Located::generated(Inline::Glyph {
            text: text.to_owned(),
            fallback: image.clone(),
            prefer_image: false,
        })
    };
    let label = RichDocument {
        blocks: vec![Located::generated(RichBlock::Paragraph(vec![
            glyph("A"),
            Located::generated(Inline::Styled {
                style: TextStyle {
                    size: Some(24.0),
                    ..Default::default()
                },
                content: vec![Located::generated(Inline::Link {
                    target: "https://example.test/guide".to_owned(),
                    tooltip: None,
                    content: vec![glyph("🌱")],
                })],
            }),
        ]))],
    };
    let measured = font.measure_rich(&label, 12.0, f64::INFINITY, &TextStyle::default(), &[]);
    assert!(measured
        .rich
        .iter()
        .any(|fragment| matches!(&fragment.paint, FragmentPaint::Text(line) if line.text == "A")));
    let fallback = measured
        .rich
        .iter()
        .find(|fragment| matches!(fragment.paint, FragmentPaint::Image(_, _)))
        .unwrap();
    assert_eq!(fallback.bounds.size.height, 24.0);
    assert_eq!(fallback.bounds.size.width, 32.0);
    assert_eq!(
        fallback.link.as_ref().unwrap().0,
        "https://example.test/guide"
    );
}
