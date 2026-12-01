use std::sync::{Arc, Mutex};

use diagrs::{
    plantuml::{
        IncludeResolver, InputOptions, InputPermissions, PlantUml, ResourceError, ResourceRequest,
        ResourceTarget,
    },
    rich_text::ImageSnapshot,
    sequence::Presentation,
    DiagnosticKind, Frontend, SourceFile,
};

const ARTWORK: &str = include_str!("../../rich-text/artwork.puml");
const CHIP: &[u8] = include_bytes!("../../rich-text/chip-vector.svg");
const UNSAFE_SVG: &[u8] =
    br#"<svg width="8" height="6"><image href="https://example.test/hidden.png"/></svg>"#;

#[derive(Clone, Default)]
struct Snapshots(Arc<Mutex<Vec<String>>>);

impl IncludeResolver for Snapshots {
    fn resolve_image(
        &self,
        request: ResourceRequest<'_>,
        _: usize,
    ) -> Result<Vec<u8>, ResourceError> {
        let target = match request.target {
            ResourceTarget::LocalFile(file) => file.to_str().unwrap(),
            ResourceTarget::Url(url) => url,
            ResourceTarget::BundledLibrary(_) => panic!("Unrequested resource kind"),
        };
        self.0.lock().unwrap().push(target.to_owned());
        match target {
            "chip-vector.svg" | "https://example.test/chip.svg" => Ok(CHIP.to_vec()),
            "unsafe.svg" => Ok(UNSAFE_SVG.to_vec()),
            _ => panic!("Unrequested image {target}"),
        }
    }

    fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        panic!("Images and navigation links must not resolve an include");
    }
}

fn frontend(resolver: Snapshots, local_files: bool, urls: bool) -> PlantUml {
    PlantUml::with_options(
        resolver,
        InputOptions {
            permissions: InputPermissions {
                local_files,
                urls,
                ..Default::default()
            },
            ..Default::default()
        },
    )
}

#[test]
fn svg_snapshots_are_bounded_and_self_contained() {
    let image = ImageSnapshot::svg(CHIP).unwrap();
    assert_eq!(image.mime_type(), "image/svg+xml");
    assert_eq!(image.dimensions(), (8, 6));
    let unsafe_inputs: &[&[u8]] = &[
        UNSAFE_SVG,
        br#"<svg width="8" height="6"><script>anything()</script></svg>"#,
        br#"<!DOCTYPE svg [<!ENTITY x SYSTEM "file:///tmp/secret">]><svg width="8" height="6">&x;</svg>"#,
        br#"<?xml-stylesheet href="https://example.test/secret.css"?><svg width="8" height="6"/>"#,
        br#"<svg width="8" height="6" onload="anything"><rect width="8" height="6"/></svg>"#,
        br#"<svg width="8" height="6"><path d="M0 0H8V6Z" fill="url(https://example.test/svg)"/></svg>"#,
        br#"<svg width="8" height="6"><foreignObject/></svg>"#,
        br#"<svg viewBox="0 0 3000 6"/>"#,
        br#"<svg width="8" height="6"><path d="M1 1L1e30 2"/></svg>"#,
    ];
    for bytes in unsafe_inputs {
        assert!(ImageSnapshot::svg(bytes).is_none());
    }
    let many = format!("<svg width='8' height='6'>{}</svg>", "<g/>".repeat(513));
    assert!(ImageSnapshot::svg(many.as_bytes()).is_none());
    let large = format!("<svg width='8' height='6'>{}</svg>", " ".repeat(128 * 1024));
    assert!(ImageSnapshot::svg(large.as_bytes()).is_none());
    let compound = format!(
        "<svg width='8' height='6'><path d='M0 0{}'/></svg>",
        "l1 1".repeat(8193)
    );
    assert!(ImageSnapshot::svg(compound.as_bytes()).is_none());
}

#[test]
fn malformed_artwork_spends_its_decode_attempt() {
    let source = SourceFile::new(
        "budget.puml",
        concat!(
        "@startuml\nsprite $bad <svg width=\"8\" height=\"6\"><script>anything()</script></svg>\n",
        "sprite $late <svg width=\"8\" height=\"6\"><rect width=\"8\" height=\"6\"/></svg>\n",
        "A -> B : <$late>\n@enduml\n",
    ),
    );
    let frontend = PlantUml::with_options(
        Snapshots::default(),
        InputOptions {
            limits: diagrs::plantuml::ExpansionLimits {
                max_operations: 1,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let blocks = frontend.analyze(&source).unwrap();
    assert_eq!(blocks[0].diagnostics().len(), 2);
    assert_eq!(blocks[0].diagnostics()[0].kind, DiagnosticKind::Unsupported);
    assert_eq!(
        blocks[0].diagnostics()[1].kind,
        DiagnosticKind::ExpansionLimit
    );
}

#[test]
fn palette_rows_remain_literal_inside_an_enabled_conditional() {
    let source = SourceFile::new(
        "conditional.puml",
        concat!(
            "@startuml\n!if 1 == 1\nsprite palette [2x1/color] {\n$G!#\n}\n!endif\n",
            "A -> B : <$palette>\n@enduml\n",
        ),
    );
    let resolver = Snapshots::default();
    let frontend = PlantUml::with_options(
        resolver.clone(),
        InputOptions {
            permissions: InputPermissions {
                conditionals: true,
                functions_and_expressions: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let blocks = frontend.analyze(&source).unwrap();
    blocks[0].validate_strict().unwrap();
    let sprite = &blocks[0]
        .presentation::<Presentation>()
        .unwrap()
        .document
        .sprites[0];
    assert_eq!(sprite.image.as_ref().unwrap().dimensions(), (2, 1));
    assert_eq!(
        source.slice(&sprite.origin.authored),
        Some("sprite palette [2x1/color] {")
    );
    assert!(resolver.0.lock().unwrap().is_empty());
}

#[test]
fn svg_uses_only_the_matching_resource_grant_and_recovers_after_rejection() {
    let source = SourceFile::new("svg-input.puml", concat!(
        "@startuml\nA -> B : <img:chip-vector.svg> <img:https://example.test/chip.svg> <img:unsafe.svg> ",
        "[[https://example.test/guide Guide]]\nA -> B : **sibling**\n@enduml\n",
    ));
    for (local, urls, targets) in [
        (false, false, vec![]),
        (true, false, vec!["chip-vector.svg", "unsafe.svg"]),
        (false, true, vec!["https://example.test/chip.svg"]),
        (
            true,
            true,
            vec![
                "chip-vector.svg",
                "https://example.test/chip.svg",
                "unsafe.svg",
            ],
        ),
    ] {
        let resolver = Snapshots::default();
        let blocks = frontend(resolver.clone(), local, urls)
            .analyze(&source)
            .unwrap();
        assert_eq!(*resolver.0.lock().unwrap(), targets);
        let data = blocks[0].presentation::<Presentation>().unwrap();
        assert!(data
            .rich_events
            .values()
            .any(|label| label.plain_text().contains("Guide")));
        assert!(data
            .rich_events
            .values()
            .any(|label| label.plain_text() == "sibling"));
        if local {
            let diagnostic = blocks[0]
                .diagnostics()
                .iter()
                .find(|item| item.kind == DiagnosticKind::Unsupported)
                .unwrap();
            assert_eq!(
                source.slice(diagnostic.source.as_ref().unwrap()),
                Some("<img:unsafe.svg>")
            );
        }
    }
}

#[test]
fn packed_and_authored_sprite_artwork_need_no_resource_grants() {
    let source = SourceFile::new("artwork.puml", ARTWORK);
    let resolver = Snapshots::default();
    let blocks = frontend(resolver.clone(), false, false)
        .analyze(&source)
        .unwrap();
    assert!(resolver.0.lock().unwrap().is_empty());
    assert_eq!(blocks[0].diagnostics().len(), 1);
    assert_eq!(
        blocks[0].diagnostics()[0].kind,
        DiagnosticKind::PolicyDenied
    );
    let data = blocks[0].presentation::<Presentation>().unwrap();
    let sprites = &data.document.sprites;
    for (sprite, levels, height) in [(&sprites[0], 4, 5), (&sprites[1], 8, 3)] {
        let pixels = sprite.pixels().unwrap();
        assert_eq!(pixels.dimensions(), (4, height));
        assert_eq!(pixels.levels(), levels);
        for (row, samples) in pixels.rows().enumerate() {
            for (column, sample) in samples.iter().enumerate() {
                assert_eq!(*sample, ((row + column) % usize::from(levels)) as u8);
            }
        }
        assert!(source
            .slice(&sprite.origin.authored)
            .unwrap()
            .starts_with("sprite $packed"));
    }
    assert_eq!(sprites[2].image.as_ref().unwrap().dimensions(), (3, 2));
    assert_eq!(sprites[3].image.as_ref().unwrap().dimensions(), (12, 10));
    assert!(source
        .slice(&sprites[3].origin.authored)
        .unwrap()
        .starts_with("sprite orbit <svg"));
}

#[test]
fn file_sprites_use_authored_paths_and_independent_local_permission() {
    struct Files;

    impl IncludeResolver for Files {
        fn resolve_resource(
            &self,
            request: ResourceRequest<'_>,
        ) -> Result<SourceFile, ResourceError> {
            assert_eq!(
                request.target,
                ResourceTarget::LocalFile(std::path::Path::new("parts/assets.puml"))
            );
            Ok(SourceFile::new(
                "project/parts/assets.puml",
                concat!(
                    "sprite $raster artwork badge.png\n",
                    "sprite $unsafe unsafe.svg\n",
                ),
            ))
        }

        fn resolve_image(
            &self,
            request: ResourceRequest<'_>,
            _: usize,
        ) -> Result<Vec<u8>, ResourceError> {
            assert_eq!(
                request.site.path(),
                std::path::Path::new("project/parts/assets.puml")
            );
            match request.target {
                ResourceTarget::LocalFile(path)
                    if path == std::path::Path::new("artwork badge.png") =>
                {
                    Ok(include_bytes!("../../rich-text/chip.png").to_vec())
                }
                ResourceTarget::LocalFile(path) if path == std::path::Path::new("unsafe.svg") => {
                    Ok(UNSAFE_SVG.to_vec())
                }
                _ => panic!("Unexpected image target {:?}", request.target),
            }
        }
    }

    let source = SourceFile::new(
        "project/input.puml",
        concat!(
            "@startuml\n!include parts/assets.puml\n",
            "sprite $remote https://example.test/a.png\n",
            "sprite $archive package.zip~a.png\n",
            "A -> B : <$raster*2> <$raster> <$unsafe>\n@enduml\n",
        ),
    );
    let block = PlantUml::with_options(
        Files,
        InputOptions {
            permissions: InputPermissions {
                local_files: true,
                urls: true,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .analyze(&source)
    .unwrap()
    .remove(0);
    let diagnostics = block.diagnostics();
    assert_eq!(diagnostics.len(), 3);
    assert!(diagnostics
        .iter()
        .any(|d| d.kind == DiagnosticKind::PolicyDenied
            && source.slice(d.source.as_ref().unwrap())
                == Some("sprite $remote https://example.test/a.png")));
    assert!(diagnostics
        .iter()
        .any(|d| d.kind == DiagnosticKind::Unsupported
            && source.slice(d.source.as_ref().unwrap())
                == Some("sprite $archive package.zip~a.png")));
    let data = block.presentation::<Presentation>().unwrap();
    let sprites = &data.document.sprites;
    assert_eq!(sprites[0].data, "artwork badge.png");
    assert_eq!(
        sprites[0].origin.authored.path(),
        std::path::Path::new("project/parts/assets.puml")
    );
    assert_eq!(sprites[0].image.as_ref().unwrap().dimensions(), (8, 6));
    assert!(sprites[1].image.is_none());
    assert!(sprites[2].image.is_none());
    assert!(sprites[3].image.is_none());

    let source = SourceFile::new(
        "default.puml",
        "@startuml\nsprite $raster chip.png\nA -> B : <$raster>\n@enduml\n",
    );
    for urls in [false, true] {
        let resolver = Snapshots::default();
        let block = frontend(resolver.clone(), false, urls)
            .analyze(&source)
            .unwrap()
            .remove(0);
        assert!(resolver.0.lock().unwrap().is_empty());
        assert_eq!(block.diagnostics()[0].kind, DiagnosticKind::PolicyDenied);
        assert_eq!(
            source.slice(block.diagnostics()[0].source.as_ref().unwrap()),
            Some("sprite $raster chip.png")
        );
        assert!(block
            .presentation::<Presentation>()
            .unwrap()
            .document
            .sprites[0]
            .image
            .is_none());
    }
}

#[test]
fn static_webp_is_bounded_and_file_sprite_access_requires_local_permission() {
    #[derive(Clone, Default)]
    struct Webp(Arc<Mutex<Vec<String>>>);

    impl IncludeResolver for Webp {
        fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
            panic!("Image resources use the snapshot port")
        }

        fn resolve_image(
            &self,
            request: ResourceRequest<'_>,
            _: usize,
        ) -> Result<Vec<u8>, ResourceError> {
            let ResourceTarget::LocalFile(file) = request.target else {
                panic!("Unexpected non-local request");
            };
            let name = file.to_str().unwrap();
            self.0.lock().unwrap().push(name.to_owned());
            let simple = include_bytes!("../../rich-text/chip.webp");
            Ok(match name {
                "simple.webp" => simple.to_vec(),
                "alpha.webp" => include_bytes!("../../rich-text/chip-alpha.webp").to_vec(),
                "lossless.webp" => include_bytes!("../../rich-text/chip-lossless.webp").to_vec(),
                "huge.webp" => {
                    let mut data = simple.to_vec();
                    let payload = data.windows(4).position(|bytes| bytes == b"VP8 ").unwrap() + 8;
                    data[payload + 6..payload + 8].copy_from_slice(&10000u16.to_le_bytes());
                    data
                }
                _ => panic!("Unexpected image"),
            })
        }
    }

    let source = SourceFile::new(
        "webp.puml",
        concat!(
            "@startuml\nsprite $a simple.webp\nsprite $b alpha.webp\nsprite $c lossless.webp\n",
            "sprite $huge huge.webp\nA -> B : <$a> <$b> <$c> <$huge>\n@enduml",
        ),
    );
    for local_files in [false, true] {
        let requests = Webp::default();
        let block = PlantUml::with_options(
            requests.clone(),
            InputOptions {
                permissions: InputPermissions {
                    local_files,
                    urls: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .analyze(&source)
        .unwrap()
        .remove(0);
        let sprites = &block
            .presentation::<Presentation>()
            .unwrap()
            .document
            .sprites;
        if local_files {
            assert_eq!(
                *requests.0.lock().unwrap(),
                ["simple.webp", "alpha.webp", "lossless.webp", "huge.webp"]
            );
            let artwork = sprites[0].image.as_ref().unwrap();
            assert_eq!(artwork.mime_type(), "image/png");
            assert_eq!(artwork.dimensions(), (8, 6));
            assert!(sprites[1..].iter().all(|sprite| sprite.image.is_none()));
            assert_eq!(block.diagnostics().len(), 3);
            assert!(block.diagnostics()[..2]
                .iter()
                .all(|d| d.kind == DiagnosticKind::Unsupported));
            let diagnostic = &block.diagnostics()[2];
            assert_eq!(diagnostic.kind, DiagnosticKind::ExpansionLimit);
            assert_eq!(
                source.slice(diagnostic.source.as_ref().unwrap()),
                Some("sprite $huge huge.webp")
            );
        } else {
            assert!(requests.0.lock().unwrap().is_empty());
            assert!(sprites.iter().all(|sprite| sprite.image.is_none()));
            assert_eq!(block.diagnostics().len(), 4);
            assert!(block
                .diagnostics()
                .iter()
                .all(|d| d.kind == DiagnosticKind::PolicyDenied));
        }
    }
}
