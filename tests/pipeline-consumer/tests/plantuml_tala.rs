#![cfg(all(feature = "render", not(target_arch = "wasm32")))]

use diagrs::{
    graphics::{Font, Presenter},
    plantuml::{self, PlantUml},
    structural::presentation::{StructuralPresenter, View},
    structural_pipeline, Application, Block, RenderErrorKind, RenderOptions, SourceFile,
};

#[cfg(feature = "tala")]
use diagrs::structural::presentation::PlacedGraph;
use diagrs::structural::Structural;

const LOCAL: &str = include_str!("../fixtures/plantuml-tala/local-flow.puml");
const FIXED: &str = include_str!("../fixtures/plantuml-tala/fixed-position.puml");

fn app() -> (Application, StructuralPresenter) {
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, PlantUml::default());
    app.register_pipeline(structural_pipeline(font.clone()))
        .unwrap();
    #[cfg(feature = "tala")]
    app.register_uml_renderers(&font).unwrap();
    (app, StructuralPresenter::new(font))
}

fn analyze(app: &Application, text: &str) -> (SourceFile, Vec<Block>) {
    let source = SourceFile::new("spring-style.puml", text);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    for block in &blocks {
        block.validate_strict().unwrap();
    }
    (source, blocks)
}

fn without_directives(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("' @diagrs"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn separate_authored_requests_and_unavailable_engine_are_located() {
    let (app, _) = app();
    let sibling = without_directives(LOCAL);
    let (source, blocks) = analyze(&app, &format!("{FIXED}\n{sibling}\n"));
    let selector = blocks[0].source_engine_override().unwrap();
    let pragma = blocks[0].engine_request().unwrap();
    assert_eq!(selector.name, "tala");
    assert_eq!(
        source.slice(&selector.origin.authored),
        Some("' @diagrs engine tala")
    );
    assert_eq!(pragma.name, "elk");
    assert_eq!(
        source.slice(&pragma.origin.authored),
        Some("!pragma layout elk")
    );
    assert!(blocks[1].source_engine_override().is_none());
    assert_eq!(
        app.prepare(&blocks[1], RenderOptions::default())
            .unwrap()
            .engine,
        "elk"
    );
    assert_eq!(
        app.prepare(
            &blocks[0],
            RenderOptions {
                engine: Some("elk"),
                ..Default::default()
            }
        )
        .unwrap()
        .engine,
        "elk"
    );
    let requested = app.prepare(&blocks[0], RenderOptions::default());
    #[cfg(feature = "tala")]
    assert_eq!(requested.unwrap().engine, "tala");
    #[cfg(not(feature = "tala"))]
    {
        let Err(error) = requested else {
            panic!("TALA unexpectedly registered")
        };
        assert!(
            matches!(error.kind, RenderErrorKind::MissingEngine { requested: Some(ref name) } if name == "tala")
        );
        assert_eq!(error.source, selector.origin.authored);
        assert!(blocks[0].model::<Structural>().is_some());
    }
}

#[test]
fn literal_comments_and_late_hints_are_inert() {
    let text = concat!(
        "@startuml\n!pragma layout elk\n",
        "/'\n' @diagrs engine tala\n'/\n",
        "component Controller\n",
        "note right of Controller\n{{{\n' @diagrs engine tala\n",
        "' @diagrs tala near missing\n}}}\nend note\n",
        "package Service {\ncomponent Handler\n",
        "' @diagrs tala position top=bad\n}\n",
        "Controller --> Handler\n@enduml\n",
    );
    let (app, presenter) = app();
    let (_, blocks) = analyze(&app, text);
    assert!(blocks[0].source_engine_override().is_none());
    let result = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    let measured = presenter.measure(result.view::<View>().unwrap());
    assert!(measured.package_placement.is_empty());
    assert!(measured.package_layout_diagnostics.is_empty());
    assert_eq!(result.engine, "elk");
}

#[test]
fn package_hints_use_the_nested_occurrence_and_tala_only_reports_errors() {
    let (app, presenter) = app();
    let invalid = LOCAL.replace("near presentation", "near unknownPackage");
    let (source, blocks) = analyze(&app, &invalid);
    let elk = app
        .prepare(
            &blocks[0],
            RenderOptions {
                engine: Some("elk"),
                ..Default::default()
            },
        )
        .unwrap();
    let view = elk.view::<View>().unwrap();
    let measured = presenter.measure(view);
    let (subject, hints) = measured.package_placement.iter().next().unwrap();
    assert_eq!(
        view.nodes
            .iter()
            .find(|node| node.id == *subject)
            .unwrap()
            .kind,
        diagrs::structural::ElementKind::Package
    );
    assert!(view
        .nodes
        .iter()
        .find(|node| node.id == *subject)
        .unwrap()
        .parent
        .is_some());
    assert_eq!(
        hints.direction.as_ref().unwrap().value,
        diagrs::Direction::Right
    );
    let diagnostic = &measured.package_layout_diagnostics[0];
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("' @diagrs tala near unknownPackage")
    );
    #[cfg(feature = "tala")]
    {
        let Err(error) = app.prepare(&blocks[0], RenderOptions::default()) else {
            panic!("invalid hint accepted")
        };
        assert_eq!(&error.source, diagnostic.source.as_ref().unwrap());
        assert!(
            matches!(error.kind, RenderErrorKind::Layout { ref engine, .. } if engine == "tala")
        );
    }
}

#[test]
fn repeated_component_packages_reopen_the_existing_occurrence() {
    let (app, _) = app();
    let input = concat!(
        "@startuml\n",
        "package LayerA {\n  package Shared as repeated {\n    component X\n  }\n}\n",
        "package LayerB {\n  package Shared as repeated {\n    component Y\n  }\n  Y --> repeated\n}\n",
        "@enduml\n",
    );
    let (_, blocks) = analyze(&app, input);
    let model = blocks[0].model::<Structural>().unwrap();
    let mut groups = model
        .elements()
        .iter()
        .filter(|element| element.alias.as_deref() == Some("repeated"));
    let shared = groups.next().unwrap();
    assert!(groups.next().is_none());
    for name in ["X", "Y"] {
        let component = model
            .elements()
            .iter()
            .find(|element| element.name == name)
            .unwrap();
        assert_eq!(component.parent, Some(shared.id));
    }
}

#[cfg(feature = "tala")]
#[test]
fn malformed_duplicate_and_ambiguous_hints_are_located() {
    let (app, _) = app();
    let ambiguous = concat!(
        "@startuml\n' @diagrs engine tala\n",
        "package LayerA {\n  package Presentation as presentation {\n    class Controller\n  }\n}\n",
        "package LayerB {\n  package OtherPresentation as presentation {\n    class OtherController\n  }\n}\n",
        "package Request {\n  ' @diagrs tala near presentation\n  class RequestHandler\n}\n",
        "@enduml\n",
    ).to_owned();
    let malformed = FIXED.replace("left=420 top=160", "top=160");
    let duplicate = LOCAL.replace(
        "direction right",
        "direction right\n    ' @diagrs tala direction left",
    );
    for (input, message, directive) in [
        (ambiguous, "Ambiguous", "' @diagrs tala near presentation"),
        (malformed, "Malformed", "' @diagrs tala position top=160"),
        (duplicate, "Repeated", "' @diagrs tala direction left"),
    ] {
        let (source, blocks) = analyze(&app, &input);
        let Err(error) = app.prepare(&blocks[0], RenderOptions::default()) else {
            panic!("invalid hint accepted")
        };
        assert_eq!(source.slice(&error.source), Some(directive));
        assert!(
            matches!(error.kind, RenderErrorKind::Layout { message: detail, .. } if detail.contains(message))
        );
        assert!(app
            .prepare(
                &blocks[0],
                RenderOptions {
                    engine: Some("elk"),
                    ..Default::default()
                }
            )
            .is_ok());
    }
}

#[cfg(feature = "tala")]
#[test]
fn fixed_position_is_exact_and_export_fits_separately() {
    use diagrs::graphics::Point;

    let (app, presenter) = app();
    for (x, y) in [(420, 160), (-90, -110)] {
        let input = FIXED.replace("left=420 top=160", &format!("left={x} top={y}"));
        let (_, blocks) = analyze(&app, &input);
        let prepared = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
        let measured = presenter.measure(prepared.view::<View>().unwrap());
        let (&id, _) = measured.package_placement.iter().next().unwrap();
        let bounds = prepared.placement::<PlacedGraph>().unwrap().nodes[&id].bounds;
        assert_eq!(
            bounds.origin,
            Point {
                x: f64::from(x),
                y: f64::from(y)
            }
        );
        let svg = app.render(&blocks[0], None, &diagrs::svg::Svg).unwrap();
        assert!(String::from_utf8(svg.artifact.bytes)
            .unwrap()
            .contains("<svg"));
        let png = app
            .render(
                &blocks[0],
                None,
                &diagrs::png::Png::new(diagrs::png::SvgRasterizer),
            )
            .unwrap();
        assert!(png.artifact.bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}

#[cfg(feature = "tala")]
#[test]
fn out_of_range_position_reports_its_own_directive() {
    let text = FIXED
        .replace(
            "component Controller",
            "' @diagrs tala position left=200 top=120\n component Controller",
        )
        .replace("left=420 top=160", "left=1000000001 top=160");
    let (app, _) = app();
    let (source, blocks) = analyze(&app, &text);
    let Err(error) = app.prepare(&blocks[0], RenderOptions::default()) else {
        panic!("out of range position accepted")
    };
    assert_eq!(
        source.slice(&error.source),
        Some("' @diagrs tala position left=1000000001 top=160")
    );
    assert!(matches!(error.kind, RenderErrorKind::Layout { ref engine, .. } if engine == "tala"));
}

#[cfg(feature = "tala")]
#[test]
fn nested_geometry_routes_and_local_direction_are_repeatable() {
    let (app, presenter) = app();
    let (_, blocks) = analyze(&app, LOCAL);
    let result = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    let measured = presenter.measure(result.view::<View>().unwrap());
    let (&subject, hints) = measured.package_placement.iter().next().unwrap();
    let target = hints.near.as_ref().unwrap().value;
    assert_ne!(subject, target);
    let placed = result.placement::<PlacedGraph>().unwrap();
    let repeated = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    let repeated = repeated.placement::<PlacedGraph>().unwrap();
    assert_eq!(placed.nodes.len(), measured.nodes.len());
    assert_eq!(placed.edges.len(), measured.edges.len());
    assert_eq!(measured.notes.len(), 1);
    for node in &measured.nodes {
        let shape = &placed.nodes[&node.id];
        assert_eq!(shape.bounds, repeated.nodes[&node.id].bounds);
        assert_eq!(shape.labels, repeated.nodes[&node.id].labels);
        assert_eq!(shape.labels.len(), node.labels.len());
        if let Some(parent) = node.parent {
            let frame = placed.nodes[&parent].bounds;
            assert!(shape.bounds.origin.x >= frame.origin.x);
            assert!(shape.bounds.origin.y >= frame.origin.y);
        }
    }
    for edge in &measured.edges {
        let route = &placed.edges[&edge.id];
        assert_eq!(route.route, repeated.edges[&edge.id].route);
        assert_eq!(route.label, repeated.edges[&edge.id].label);
        assert_eq!(route.label.is_some(), edge.label.is_some());
        if measured
            .nodes
            .iter()
            .any(|node| node.id == edge.from && node.parent == Some(subject))
        {
            assert!(
                placed.nodes[&edge.from].bounds.origin.x < placed.nodes[&edge.to].bounds.origin.x
            );
        }
    }

    let vertical = LOCAL.replace("direction right", "direction down");
    let (_, blocks) = analyze(&app, &vertical);
    let result = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    let down = result.placement::<PlacedGraph>().unwrap();
    let internal = measured
        .edges
        .iter()
        .find(|edge| {
            measured
                .nodes
                .iter()
                .any(|node| node.id == edge.from && node.parent == Some(subject))
        })
        .unwrap();
    assert!(down.nodes[&internal.from].bounds.origin.y < down.nodes[&internal.to].bounds.origin.y);
}
