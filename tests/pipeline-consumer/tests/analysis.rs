use diagrs::{Family, SourceFile};
use pipeline_consumer::{application, Inventory, FIXTURE, FIXTURE_PATH, NOTATION};

#[test]
fn checks_catalog_from_an_analysis_only_model() {
    let source = SourceFile::new(FIXTURE_PATH, FIXTURE);
    let blocks = application().analyze(NOTATION, &source).unwrap();
    let [block] = blocks.as_slice() else {
        panic!("expected exactly one block");
    };
    assert_eq!(block.family_key(), Some(Inventory::KEY));
    assert_eq!(source.slice(block.source()), Some(FIXTURE));

    let model = block.model::<Inventory>().unwrap();
    let [first, second] = model.nodes.as_slice() else {
        panic!("expected exactly two entities");
    };
    assert_eq!((&*first.name, &*second.name), ("Café", "Store"));
    assert_ne!(first.id, second.id);
    let [relation] = model.relations.as_slice() else {
        panic!("expected exactly one relation");
    };
    assert_eq!((relation.from, relation.to), (first.id, second.id));
    assert_eq!(source.slice(&relation.source), Some("Café -> Store"));

    let catalog = ["Café"];
    let missing: Vec<_> = model
        .nodes
        .iter()
        .filter(|node| !catalog.contains(&node.name.as_str()))
        .collect();
    let [entry] = missing.as_slice() else {
        panic!("expected exactly one missing catalog entry");
    };
    assert_eq!(entry.id, second.id);
    assert_eq!(entry.name_source.path(), std::path::Path::new(FIXTURE_PATH));
    assert_eq!(entry.name_source.bytes(), 16..21);
    assert_eq!(source.slice(&entry.name_source), Some("Store"));
}
