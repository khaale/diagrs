use std::collections::HashMap;

use diagrs_core::inspection::{origin, InspectionVersion};
use serde_json::{json, Value};

use crate as st;

pub(crate) fn project(model: &st::Model, version: InspectionVersion) -> Value {
    let ids: HashMap<_, _> = model
        .elements()
        .iter()
        .enumerate()
        .map(|(index, element)| (element.id, index))
        .collect();
    let elements: Vec<_> = model
        .elements()
        .iter()
        .map(|element| {
            use st::{ElementKind::*, PortKind::*};
            let kind = match element.kind {
                Package => "package",
                Component => "component",
                Rectangle => "rectangle",
                Interface => "interface",
                Symbol(symbol) if version == InspectionVersion::V2 => symbol.key(),
                Symbol(_) => "rectangle",
                Port(Bidirectional) => "port",
                Port(Input) => "port_in",
                Port(Output) => "port_out",
            };
            json!({
                "id": ids[&element.id], "kind": kind, "parent": element.parent.map(|id| ids[&id]),
                "name": element.name, "alias": element.alias, "roles": element.roles,
                "implicit": element.implicit, "origin": origin(&element.origin),
            })
        })
        .collect();
    let relations: Vec<_> = model
        .relations()
        .iter()
        .enumerate()
        .map(|(id, relation)| {
            use st::{Direction::*, RelationKind::*};
            let kind = match relation.kind {
                Link => "link",
                Dependency => "dependency",
                Bidirectional => "bidirectional",
            };
            let direction = relation.direction.map(|direction| match direction {
                Left => "left",
                Right => "right",
                Up => "up",
                Down => "down",
            });
            json!({
                "id": id, "kind": kind, "from": ids[&relation.from], "to": ids[&relation.to],
                "label": relation.label, "hidden": relation.hidden, "direction": direction,
                "origin": origin(&relation.origin),
            })
        })
        .collect();
    json!({"kind": "structural", "elements": elements, "relations": relations})
}
