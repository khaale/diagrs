#![cfg(feature = "render")]

use std::io::Cursor;

use diagrs::{
    graphics::{Color, Font, Paint, Point, Rect},
    plantuml::{
        BundledLibraries, Document, IncludeResolver, InputOptions, InputPermissions, ResourceError,
        ResourceRequest, ResourceTarget,
    },
    png::Png,
    structural::{
        presentation::{LabelContent, ModelObject, PlacedGraph, View},
        Structural,
    },
    svg::Svg,
    Application, Block, Prepared, SourceFile,
};

const C4: &str = include_str!("../../plantuml-baseline/cases/c4-container/input.puml");
const CONTEXT: &str = include_str!("../../../crates/notations/plantuml/stdlib/c4/C4_Context.puml");

const EXTERNAL: &str =
    include_str!("../../plantuml-baseline/cases/c4-external-containers/input.puml");
const CONTAINER_LIBRARY: &str =
    include_str!("../../../crates/notations/plantuml/stdlib/c4/C4_Container.puml");
const TAG_ORDER: &str = include_str!("../fixtures/library-preprocessing/c4-tag-order.puml");

fn c4_permissions() -> InputPermissions {
    InputPermissions {
        bundled_libraries: true,
        macros_and_procedures: true,
        functions_and_expressions: true,
        conditionals: true,
        loops: true,
        ..Default::default()
    }
}

fn analyze(input: &str, resolver: &impl IncludeResolver, permissions: InputPermissions) -> Block {
    let source = SourceFile::new("input.puml", input);
    let block = Document::scan(&source)
        .expand_with_options(
            0,
            resolver,
            InputOptions {
                permissions,
                ..InputOptions::default()
            },
        )
        .unwrap()
        .analyze();
    assert!(block.validate_strict().is_ok(), "{:?}", block.diagnostics());
    block
}

fn application() -> Application {
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    app
}

fn contained(inner: Rect, outer: Rect) -> bool {
    inner.origin.x >= outer.origin.x
        && inner.origin.y >= outer.origin.y
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height
}

fn card(prepared: &Prepared, fill: Color) -> Rect {
    prepared
        .scene
        .items
        .iter()
        .find_map(|item| match item.paint {
            Paint::Box {
                bounds,
                fill: color,
                ..
            } if fill == color => Some(bounds),
            _ => None,
        })
        .unwrap()
}

#[test]
fn c4_element_tags_keep_role_order_and_model_identities() {
    let source = SourceFile::new("input.puml", TAG_ORDER);
    let expanded = Document::scan(&source)
        .expand_with_options(
            0,
            &BundledLibraries,
            InputOptions {
                permissions: c4_permissions(),
                ..Default::default()
            },
        )
        .unwrap();
    let block = expanded.analyze();
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let [reader, api, next] = model.elements() else {
        panic!("expected three elements");
    };
    assert_eq!(reader.roles, ["verified", "internal", "person"]);
    assert_eq!(reader.alias.as_deref(), Some("U"));
    assert_eq!(reader.name, "Reader");
    assert_eq!(api.roles, ["container"]);
    assert_eq!(next.roles, ["container"]);

    let origin = &reader.origin;
    assert_eq!(
        source.slice(origin.location()),
        Some(r#"Person(U, Reader, $descr="Reads, writes", $tags="verified+internal")"#)
    );
    assert_eq!(
        source.slice(&origin.includes[0]),
        Some("!include <C4/C4_Container>")
    );
    assert_eq!(
        expanded.authored_slice(&origin.invocations[0].definition),
        CONTEXT.lines().nth(178).map(str::trim)
    );

    let untagged = TAG_ORDER.replace(r#", $tags="verified+internal""#, "");
    let untagged = analyze(&untagged, &BundledLibraries, c4_permissions());
    let untagged_model = untagged.model::<Structural>().unwrap();
    assert!(model
        .elements()
        .iter()
        .map(|element| element.id)
        .eq(untagged_model.elements().iter().map(|element| element.id)));
    let [relation] = model.relations() else {
        panic!("expected one relation");
    };
    assert_eq!((relation.from, relation.to), (reader.id, api.id));
    assert_eq!(
        relation.label.as_deref(),
        Some(r"**calls, reads**\n//<size:12>[HTTPS]</size>//")
    );
    assert_eq!(
        source.slice(relation.origin.location()),
        Some(r#"Rel(U, Api, $label="calls, reads", $techn="HTTPS")"#)
    );
}

#[test]
fn unchanged_c4_exports_library_styles_and_measured_sprite() {
    let block = analyze(C4, &BundledLibraries, c4_permissions());
    let model = block.model::<Structural>().unwrap();
    let [user, api] = model.elements() else {
        panic!("expected two elements")
    };
    assert_eq!((user.name.as_str(), api.name.as_str()), ("User", "API"));
    assert_eq!(user.origin.location().bytes(), 37..54);
    assert_eq!(api.origin.location().bytes(), 55..84);
    let [relation] = model.relations() else {
        panic!("expected one relation")
    };
    assert_eq!((relation.from, relation.to), (user.id, api.id));
    assert_eq!(relation.label.as_deref(), Some("calls"));
    assert_eq!(relation.origin.location().bytes(), 85..105);

    let app = application();
    let rendered = app.render(&block, None, &Svg).unwrap();
    let view: &View = rendered.prepared.view().unwrap();
    let placed: &PlacedGraph = rendered.prepared.placement().unwrap();
    let route = &placed.edges[&view.edges[0].id].route;
    let user_fill = Color(8, 66, 123);
    let api_fill = Color(67, 141, 213);
    let user_card = card(&rendered.prepared, user_fill);
    let api_card = card(&rendered.prepared, api_fill);
    // Graphviz spline endpoints can sit a fraction of a pixel outside the card.
    let touches_card = |point: Point, bounds: Rect| {
        let tolerance = 0.8;
        point.x >= bounds.origin.x - tolerance
            && point.y >= bounds.origin.y - tolerance
            && point.x <= bounds.origin.x + bounds.size.width + tolerance
            && point.y <= bounds.origin.y + bounds.size.height + tolerance
    };
    assert!(
        touches_card(route[0], user_card),
        "route starts at {:?}, user card is {user_card:?}",
        route[0]
    );
    assert!(
        touches_card(*route.last().unwrap(), api_card),
        "route ends at {:?}, API card is {api_card:?}",
        route.last().unwrap()
    );

    let mut sprite_origin = None;
    for item in &rendered.prepared.scene.items {
        let bounds = match item.occurrence {
            Some(id) if id == view.nodes[0].id => user_card,
            Some(id) if id == view.nodes[1].id => api_card,
            _ => continue,
        };
        match &item.paint {
            Paint::Text { origin, text, fill } => {
                assert_eq!(*fill, Color::WHITE);
                assert!(contained(
                    Rect {
                        origin: *origin,
                        size: text.size
                    },
                    bounds
                ));
            }
            Paint::Group { offset, items, .. } => {
                assert_eq!(bounds, user_card);
                assert!(items.iter().any(|item| matches!(
                    item.paint,
                    Paint::Path {
                        fill: Some(Color::WHITE),
                        ..
                    }
                )));
                sprite_origin = Some(*offset);
            }
            _ => {}
        }
    }
    let origin = sprite_origin.unwrap();
    let measured = diagrs::structural::presentation::StructuralPresenter::new(
        Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap(),
    );
    use diagrs::graphics::Presenter as _;
    let measured = measured.measure(view);
    let sprite = &measured.nodes[0].labels[1];
    assert!(matches!(sprite.content, LabelContent::Sprite(_)));
    assert_eq!((sprite.size.width, sprite.size.height), (48.0, 48.0));
    assert!(contained(
        Rect {
            origin,
            size: sprite.size
        },
        user_card
    ));

    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    let xml = roxmltree::Document::parse(svg).unwrap();
    let labels: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("title"))
        .filter_map(|n| n.text())
        .collect();
    assert_eq!(
        labels,
        ["«person»", "User", "«container»", "API", "[Rust]", "calls"]
    );
    let arrow = xml
        .descendants()
        .find(|n| n.has_tag_name("path") && n.attribute("stroke") == Some("#666666"))
        .unwrap();
    // The path starts the shaft and then a separate open arrowhead.
    assert_eq!(arrow.attribute("d").unwrap().matches('M').count(), 2);

    let artifact = app.render(&block, None, &Png::default()).unwrap().artifact;
    let mut decoder = png::Decoder::new(Cursor::new(artifact.bytes))
        .read_info()
        .unwrap();
    let mut raster = vec![0; decoder.output_buffer_size().unwrap()];
    let info = decoder.next_frame(&mut raster).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let sample = |point: Point| {
        let i = (point.y as usize * info.width as usize + point.x as usize) * 4;
        &raster[i..i + 4]
    };
    let sprite_pixel = |x, y| sample(origin.offset(Point { x, y }));
    assert_eq!(sprite_pixel(24.0, 12.0), [255, 255, 255, 255]);
    assert_eq!(sprite_pixel(24.0, 25.0), [8, 66, 123, 255]);
    assert_eq!(sprite_pixel(24.0, 36.0), [255, 255, 255, 255]);
    assert_eq!(
        sample(api_card.origin.offset(Point { x: 4.0, y: 4.0 })),
        [67, 141, 213, 255]
    );

    let equivalent = format!(
        r#"@startuml
skinparam defaultTextAlignment center
skinparam rectangle {{
    StereotypeFontSize 12
}}
skinparam rectangle<<person>> {{
    StereotypeFontColor white
    FontColor white
    BackgroundColor #08427B
    BorderColor #073B6F
}}
skinparam rectangle<<container>> {{
    StereotypeFontColor white
    FontColor white
    BackgroundColor #438DD5
    BorderColor #3C7FC0
}}
skinparam arrow {{
    Color #666666
    FontColor #666666
    FontSize 12
}}
sprite $authored {}
rectangle "<$authored>\n== User" <<person>> as U
rectangle "== API\n//<size:12>[Rust]</size>//" <<container>> as Api
U -->> Api : **calls**
@enduml"#,
        CONTEXT.split_once("sprite $person ").unwrap().1.trim(),
    );
    let authored = analyze(&equivalent, &BundledLibraries, InputPermissions::default());
    assert_eq!(
        app.render(&authored, None, &Svg).unwrap().artifact.bytes,
        rendered.artifact.bytes,
    );
}

#[test]
fn same_name_procedure_has_its_authored_presentation() {
    let input = include_str!("../../plantuml-baseline/cases/local-person/input.puml");
    let defs = include_str!("../../plantuml-baseline/cases/local-person/defs.iuml");
    struct LocalFile(&'static str);
    impl IncludeResolver for LocalFile {
        fn resolve_resource(
            &self,
            request: ResourceRequest<'_>,
        ) -> Result<SourceFile, ResourceError> {
            match request.target {
                ResourceTarget::LocalFile(path) if path == std::path::Path::new("defs.iuml") => {
                    Ok(SourceFile::new(path, self.0))
                }
                _ => Err(ResourceError::NotFound),
            }
        }
    }
    let block = analyze(
        input,
        &LocalFile(defs),
        InputPermissions {
            local_files: true,
            macros_and_procedures: true,
            ..Default::default()
        },
    );
    let rendered = application().render(&block, None, &Svg).unwrap();
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    let xml = roxmltree::Document::parse(svg).unwrap();
    let labels: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("title"))
        .filter_map(|n| n.text())
        .collect();
    assert_eq!(labels, ["«service»", "Batch worker"]);
    assert!(!rendered
        .prepared
        .scene
        .items
        .iter()
        .any(|item| matches!(item.paint, Paint::Group { .. })));
    assert!(!svg.contains("#08427b"));
}

#[test]
fn external_container_keeps_roles_origins_and_presentation() {
    let source = SourceFile::new("input.puml", EXTERNAL);
    let expanded = Document::scan(&source)
        .expand_with_options(
            0,
            &BundledLibraries,
            InputOptions {
                permissions: c4_permissions(),
                ..Default::default()
            },
        )
        .unwrap();
    let block = expanded.analyze();
    block.validate_strict().unwrap();

    let model = block.model::<Structural>().unwrap();
    let [external, internal] = model.elements() else {
        panic!("expected two declared containers");
    };
    for (element, role, alias, name, call, definition_line) in [
        (
            external,
            "external_container",
            "gateway",
            "Customer gateway",
            r#"Container_Ext(gateway, "Customer gateway", "HTTPS", "Outside the system")"#,
            84,
        ),
        (
            internal,
            "container",
            "ledger",
            "Ledger service",
            r#"Container(ledger, "Ledger service", "Rust")"#,
            72,
        ),
    ] {
        assert_eq!(element.kind, diagrs::structural::ElementKind::Rectangle);
        assert!(!element.implicit);
        assert_eq!(element.roles, [role]);
        assert_eq!(element.alias.as_deref(), Some(alias));
        assert_eq!(element.name, name);
        assert_eq!(source.slice(element.origin.location()), Some(call));
        let invocation = &element.origin.invocations[0];
        let definition = &invocation.definition;
        assert!(definition.path().ends_with("C4/C4_Container.puml"));
        assert_eq!(
            CONTAINER_LIBRARY[..definition.bytes().start]
                .lines()
                .count(),
            definition_line
        );
        assert_eq!(
            expanded.authored_slice(definition),
            Some(
                CONTAINER_LIBRARY
                    .lines()
                    .nth(definition_line - 1)
                    .unwrap()
                    .trim()
            )
        );
        assert_eq!(
            source.slice(&element.origin.includes[0]),
            Some("!include <C4/C4_Container>")
        );
    }

    let [relation] = model.relations() else {
        panic!("expected one relation");
    };
    assert_eq!((relation.from, relation.to), (external.id, internal.id));
    assert_eq!(relation.label.as_deref(), Some("Submits entries"));
    assert_eq!(
        source.slice(relation.origin.location()),
        Some(r#"Rel(gateway, ledger, "Submits entries")"#)
    );

    let app = application();
    let rendered = app.render(&block, None, &Svg).unwrap();
    let view: &View = rendered.prepared.view().unwrap();
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    let xml = roxmltree::Document::parse(svg).unwrap();
    let labels: Vec<_> = xml
        .descendants()
        .filter(|node| node.has_tag_name("title"))
        .filter_map(|node| node.text())
        .collect();
    assert_eq!(
        labels,
        [
            "«external_container»",
            "Customer gateway",
            "[HTTPS]",
            "Outside the system",
            "«container»",
            "Ledger service",
            "[Rust]",
            "Submits entries",
        ]
    );

    let png = app.render(&block, None, &Png::default()).unwrap().artifact;
    let mut decoder = png::Decoder::new(Cursor::new(png.bytes))
        .read_info()
        .unwrap();
    let mut raster = vec![0; decoder.output_buffer_size().unwrap()];
    let info = decoder.next_frame(&mut raster).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    for (element, expected_fill, expected_stroke, svg_fill, svg_stroke) in [
        (
            external,
            Color(179, 179, 179),
            Color(166, 166, 166),
            "#b3b3b3",
            "#a6a6a6",
        ),
        (
            internal,
            Color(67, 141, 213),
            Color(60, 127, 192),
            "#438dd5",
            "#3c7fc0",
        ),
    ] {
        let (occurrence, _) = view
            .occurrences()
            .find(|(_, association)| association.model == ModelObject::Element(element.id))
            .unwrap();
        let card_items = || {
            rendered
                .prepared
                .scene
                .items
                .iter()
                .filter(|item| item.occurrence == Some(occurrence))
        };
        let (bounds, fill, stroke) = card_items()
            .find_map(|item| match item.paint {
                Paint::Box {
                    bounds,
                    fill,
                    stroke,
                } => Some((bounds, fill, stroke)),
                _ => None,
            })
            .unwrap();
        assert_eq!((fill, stroke), (expected_fill, expected_stroke));
        let label_fills: Vec<_> = card_items()
            .filter_map(|item| match &item.paint {
                Paint::Text { fill, .. } => Some(*fill),
                _ => None,
            })
            .collect();
        assert!(!label_fills.is_empty());
        assert!(label_fills.iter().all(|fill| *fill == Color::WHITE));

        assert!(xml.descendants().any(|node| {
            node.has_tag_name("rect")
                && node.attribute("fill") == Some(svg_fill)
                && node.attribute("stroke") == Some(svg_stroke)
                && node.attribute("x").and_then(|x| x.parse::<f64>().ok()) == Some(bounds.origin.x)
                && node.attribute("y").and_then(|y| y.parse::<f64>().ok()) == Some(bounds.origin.y)
        }));

        let interior = bounds.origin.offset(Point { x: 4.0, y: 4.0 });
        let index = (interior.y as usize * info.width as usize + interior.x as usize) * 4;
        assert_eq!(
            raster[index..index + 4],
            [expected_fill.0, expected_fill.1, expected_fill.2, 255]
        );
    }

    let linked = EXTERNAL.replace(
        r#""Outside the system")"#,
        r#""Outside the system", $link="https://example.com/gateway")"#,
    );
    let linked = analyze(&linked, &BundledLibraries, c4_permissions());
    let rendered = app.render(&linked, None, &Svg).unwrap();
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    let xml = roxmltree::Document::parse(svg).unwrap();
    assert!(xml.descendants().any(|node| {
        node.has_tag_name("a") && node.attribute("href") == Some("https://example.com/gateway")
    }));
}

#[test]
fn external_container_grant_denials_keep_diagnostic_sources_and_recover_sibling() {
    let source = SourceFile::new(
        "input.puml",
        format!("{EXTERNAL}\n@startuml\ncomponent Recovered\n@enduml\n"),
    );
    let app = application();
    let allowed = c4_permissions();
    for (permission, denied, path) in [
        (
            "bundled_libraries",
            InputPermissions {
                bundled_libraries: false,
                ..allowed
            },
            "input.puml",
        ),
        (
            "macros_and_procedures",
            InputPermissions {
                macros_and_procedures: false,
                ..allowed
            },
            "<stdlib>/C4/C4_Container.puml",
        ),
        (
            "functions_and_expressions",
            InputPermissions {
                functions_and_expressions: false,
                ..allowed
            },
            "<stdlib>/C4/C4_Container.puml",
        ),
        (
            "conditionals",
            InputPermissions {
                conditionals: false,
                ..allowed
            },
            "<stdlib>/C4/C4.puml",
        ),
        (
            "loops",
            InputPermissions {
                loops: false,
                ..allowed
            },
            "<stdlib>/C4/C4.puml",
        ),
    ] {
        let document = Document::scan(&source);
        let options = InputOptions {
            permissions: denied,
            ..Default::default()
        };
        let expanded = document
            .expand_with_options(0, &BundledLibraries, options)
            .unwrap();
        let rejected = expanded.analyze();
        let diagnostics = rejected.validate_strict().unwrap_err();
        let denied_site = diagnostics
            .iter()
            .filter(|diagnostic| {
                diagnostic.kind == diagrs::DiagnosticKind::PolicyDenied
                    && diagnostic.message.ends_with(permission)
            })
            .filter_map(|diagnostic| diagnostic.source.as_ref())
            .find(|span| span.path() == std::path::Path::new(path));
        assert!(
            denied_site
                .and_then(|span| expanded.authored_slice(span))
                .is_some(),
            "expected authored source for {permission}: {diagnostics:?}"
        );

        let recovered = document
            .expand_with_options(1, &BundledLibraries, options)
            .unwrap()
            .analyze();
        recovered.validate_strict().unwrap();
        let [element] = recovered.model::<Structural>().unwrap().elements() else {
            panic!("expected the sibling's component");
        };
        assert_eq!(element.name, "Recovered");
        assert_eq!(
            source.slice(element.origin.location()),
            Some("component Recovered")
        );
        app.render(&recovered, None, &Svg).unwrap();
    }
}
