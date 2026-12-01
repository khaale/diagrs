#![cfg(feature = "render")]

use diagrs::{Family, RenderErrorKind, RenderPipeline, Rendered, SourceFile};
use pipeline_consumer::{
    application,
    presentation::{pipeline, Csv, InventoryPresenter, InventoryView},
    Inventory, InventoryModel, FIXTURE, FIXTURE_PATH, NOTATION,
};

fn decoded_edge(rendered: &Rendered) -> [f64; 4] {
    assert_eq!(rendered.artifact.media_type, "text/csv");
    let csv = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    let mut lines = csv.lines();
    assert_eq!(lines.next(), Some("x1,y1,x2,y2"));
    let edge: Vec<_> = lines
        .next()
        .unwrap()
        .split(',')
        .map(|coordinate| coordinate.parse::<f64>().unwrap())
        .collect();
    assert_eq!(lines.next(), None);
    edge.try_into().unwrap()
}

fn assert_edge_source(
    rendered: &Rendered,
    model: &InventoryModel,
    source: &SourceFile,
    command: &str,
) {
    let [edge] = rendered.scene.lines.as_slice() else {
        panic!("expected exactly one painted edge");
    };
    let view = rendered.view::<InventoryView>().unwrap();
    let id = view.relation_at(edge.occurrence.unwrap()).unwrap();
    let relation = model.relation(id).unwrap();
    assert_eq!(relation.id, model.relations[0].id);
    assert_eq!(source.slice(&relation.source), Some(command));
}

#[test]
fn overrides_the_engine_for_one_render_and_preserves_navigation() {
    let source = SourceFile::new(FIXTURE_PATH, FIXTURE);
    let mut app = application();
    app.register_pipeline(pipeline()).unwrap();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    let model = block.model::<Inventory>().unwrap();

    let default = app.render(block, None, &Csv).unwrap();
    let replacement = app.render(block, Some("column"), &Csv).unwrap();
    let next_default = app.render(block, None, &Csv).unwrap();

    assert_eq!(decoded_edge(&default), [40.0, 8.0, 52.0, 8.0]);
    assert_eq!(decoded_edge(&replacement), [20.0, 16.0, 24.0, 28.0]);
    assert_eq!(decoded_edge(&next_default), decoded_edge(&default));
    for render in [&default, &replacement, &next_default] {
        assert_edge_source(render, model, &source, "Café -> Store");
    }
}

#[test]
fn edited_source_changes_the_model_and_exported_coordinates() {
    let original = SourceFile::new(FIXTURE_PATH, FIXTURE);
    let updated = SourceFile::new(FIXTURE_PATH, FIXTURE.replace("Café", "Cafétéria"));
    let mut app = application();
    app.register_pipeline(pipeline()).unwrap();
    let original_blocks = app.analyze(NOTATION, &original).unwrap();
    let blocks = app.analyze(NOTATION, &updated).unwrap();
    let block = &blocks[0];
    let model = block.model::<Inventory>().unwrap();

    let [first, second] = model.nodes.as_slice() else {
        panic!("expected exactly two nodes");
    };
    let [relation] = model.relations.as_slice() else {
        panic!("expected exactly one relation");
    };
    assert_eq!((&*first.name, &*second.name), ("Cafétéria", "Store"));
    assert_eq!((relation.from, relation.to), (first.id, second.id));
    for (span, bytes, slice) in [
        (&first.name_source, 5..16, "Cafétéria"),
        (&second.name_source, 22..27, "Store"),
        (&relation.from_source, 28..39, "Cafétéria"),
        (&relation.to_source, 43..48, "Store"),
        (&relation.source, 28..48, "Cafétéria -> Store"),
    ] {
        assert_eq!(span.bytes(), bytes);
        assert_eq!(updated.slice(span), Some(slice));
    }

    let before = app.render(&original_blocks[0], None, &Csv).unwrap();
    let after = app.render(block, None, &Csv).unwrap();
    assert_eq!(decoded_edge(&before), [40.0, 8.0, 52.0, 8.0]);
    assert_eq!(decoded_edge(&after), [80.0, 8.0, 92.0, 8.0]);
    assert_edge_source(&after, model, &updated, "Cafétéria -> Store");
}

#[test]
fn missing_engine_reports_the_block_and_preserves_analysis() {
    let source = SourceFile::new(FIXTURE_PATH, FIXTURE);
    let mut app = application();
    app.register_pipeline(RenderPipeline::new(InventoryPresenter))
        .unwrap();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    let before = block.model::<Inventory>().unwrap();

    let Err(error) = app.render(block, None, &Csv) else {
        panic!("expected a missing-engine diagnostic");
    };
    assert_eq!(
        error.kind,
        RenderErrorKind::MissingEngine { requested: None }
    );
    assert_eq!(error.family, Some(Inventory::KEY));
    assert_eq!(&error.block, block.source());
    assert_eq!(source.slice(&error.block), Some(FIXTURE));

    let model = block.model::<Inventory>().unwrap();
    assert!(std::ptr::eq(before, model));
    let [first, second] = model.nodes.as_slice() else {
        panic!("expected exactly two nodes");
    };
    let [relation] = model.relations.as_slice() else {
        panic!("expected exactly one relation");
    };
    assert_eq!((&*first.name, &*second.name), ("Café", "Store"));
    assert_eq!((relation.from, relation.to), (first.id, second.id));
    assert_eq!(source.slice(&first.name_source), Some("Café"));
    assert_eq!(source.slice(&second.name_source), Some("Store"));
    assert_eq!(source.slice(&relation.source), Some("Café -> Store"));
}

#[test]
fn external_family_renders_through_svg_and_rejects_an_incompatible_engine() {
    let source = SourceFile::new(FIXTURE_PATH, FIXTURE);
    let mut app = application();
    app.register_pipeline(pipeline()).unwrap();
    app.register_pipeline(diagrs::structural_pipeline(
        diagrs::graphics::Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice())
            .unwrap(),
    ))
    .unwrap();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    let render = app
        .render(block, Some("column"), &diagrs::svg::Svg)
        .unwrap();
    assert_eq!(render.artifact.media_type, "image/svg+xml");
    assert!(std::str::from_utf8(&render.artifact.bytes)
        .unwrap()
        .contains(r#"<line x1="20" y1="16" x2="24" y2="28" stroke="black"/>"#,));
    assert_edge_source(
        &render,
        block.model::<Inventory>().unwrap(),
        &source,
        "Café -> Store",
    );
    let Err(error) = app.render(block, Some("elk"), &diagrs::svg::Svg) else {
        panic!("expected incompatible engine error");
    };
    assert_eq!(error.family, Some(Inventory::KEY));
    assert_eq!(&error.source, block.source());
    assert_eq!(
        error.kind,
        RenderErrorKind::MissingEngine {
            requested: Some("elk".to_owned())
        }
    );
    assert!(block.model::<Inventory>().is_some());
}
