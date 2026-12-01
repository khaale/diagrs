use diagrs_core::inspection::{origin, InspectionVersion, PayloadSchema, Projection};
use serde_json::{json, Value};

use crate::{Model, MODEL_SCHEMA};

pub(crate) fn projector() -> Projection<Model> {
    let schema = serde_json::from_str(MODEL_SCHEMA).expect("process schema JSON");
    Projection::new(
        PayloadSchema::extension(&schema).expect("process payload schema"),
        project,
    )
}

fn project(model: &Model, _: InspectionVersion) -> Value {
    let processes: Vec<_> = model
        .processes()
        .iter()
        .map(|process| {
            json!({
                "id": process.id, "name": process.name, "origin": origin(&process.origin)
            })
        })
        .collect();
    let nodes: Vec<_> = model
        .nodes()
        .iter()
        .map(|node| {
            json!({
                "id": node.id, "process": node.process, "name": node.name,
                "kind": node.kind.as_str(), "origin": origin(&node.origin)
            })
        })
        .collect();
    let flows: Vec<_> = model
        .flows()
        .iter()
        .map(|flow| {
            json!({
                "id": flow.id, "process": flow.process, "name": flow.name,
                "source": flow.source, "target": flow.target, "origin": origin(&flow.origin)
            })
        })
        .collect();
    json!({ "processes": processes, "nodes": nodes, "flows": flows })
}
