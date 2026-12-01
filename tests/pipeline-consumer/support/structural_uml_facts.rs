//! Comparison by declaration alias and semantic relation keys. Verify source
//! locations separately against each frontend's input.

use serde_json::{json, Map, Value};

pub const EXPECTED: &str = include_str!("../fixtures/m7m/expected.json");

pub fn facts(payload: &Value) -> Value {
    let elements = payload["elements"].as_array().unwrap();
    let alias = |id: &Value| {
        let element = elements
            .iter()
            .find(|element| element["id"] == *id)
            .unwrap();
        element["alias"]
            .as_str()
            .expect("comparison fixtures have aliases")
    };
    let mut by_alias = Map::new();
    for element in elements {
        let parent = (!element["parent"].is_null()).then(|| alias(&element["parent"]));
        let previous = by_alias.insert(
            alias(&element["id"]).to_owned(),
            json!({"name": element["name"], "kind": element["kind"], "parent": parent}),
        );
        assert!(
            previous.is_none(),
            "comparison fixture aliases must be unique"
        );
    }
    let mut relations: Vec<_> = payload["relations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|relation| {
            let kind = relation["kind"].as_str().unwrap();
            let mut endpoints = [alias(&relation["from"]), alias(&relation["to"])];
            if matches!(kind, "association" | "link" | "connection") {
                endpoints.sort_unstable();
            }
            json!({
                "kind": kind, "from": endpoints[0],
                "to": endpoints[1], "label": relation["label"],
            })
        })
        .collect();
    sort(&mut relations, &["kind", "from", "to", "label"]);

    let mut result = json!({"elements": by_alias, "relations": relations});
    for (key, order) in [
        ("members", &["owner", "name", "kind", "type_name"][..]),
        ("fields", &["owner", "name", "value"][..]),
    ] {
        if let Some(inventory) = payload[key].as_array() {
            let mut inventory = inventory.clone();
            for entry in &mut inventory {
                let owner = alias(&entry["owner"]);
                let entry = entry.as_object_mut().unwrap();
                entry.remove("id");
                entry.remove("origin");
                entry.insert("owner".to_owned(), json!(owner));
            }
            sort(&mut inventory, order);
            result[key] = json!(inventory);
        }
    }
    result
}

fn sort(values: &mut [Value], order: &[&str]) {
    values.sort_by(|left, right| {
        order
            .iter()
            .map(|key| left[key].as_str())
            .cmp(order.iter().map(|key| right[key].as_str()))
    });
}
