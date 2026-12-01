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
        presentation::{LabelContent, PlacedGraph, View},
        Structural,
    },
    svg::Svg,
    Application, Block, Prepared, SourceFile,
};

const C4: &str = include_str!("../../plantuml-baseline/cases/c4-container/input.puml");
const CONTEXT: &str = include_str!("../../../crates/notations/plantuml/stdlib/c4/C4_Context.puml");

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
fn unchanged_c4_exports_library_styles_and_measured_sprite() {
    let block = analyze(
        C4,
        &BundledLibraries,
        InputPermissions {
            bundled_libraries: true,
            macros_and_procedures: true,
            functions_and_expressions: true,
            conditionals: true,
            loops: true,
            ..InputPermissions::default()
        },
    );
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
    let point_box = |origin| Rect {
        origin,
        size: Default::default(),
    };
    assert!(contained(point_box(route[0]), user_card));
    assert!(contained(point_box(*route.last().unwrap()), api_card));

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
