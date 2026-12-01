use std::collections::HashMap;

use serde_json::{json, Value};

use crate::{sequence as seq, structural as st, Block};

use super::origin;

pub(super) fn project(block: &Block) -> Option<Value> {
    if let Some(model) = block.model::<st::Structural>() {
        return Some(structural(model));
    }
    block.model::<seq::Sequence>().map(sequence)
}

fn structural(model: &st::Model) -> Value {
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

fn sequence(model: &seq::Model) -> Value {
    let participants: Vec<_> = model.participants.iter().enumerate().map(|(id, item)| json!({
        "id": id, "name": item.name, "alias": item.alias, "kind": participant_kind(item.kind),
        "implicit": item.implicit, "origin": origin(&item.origin),
    })).collect();
    let events: Vec<_> = model.events.iter().enumerate().map(|(id, item)| {
        let fact = match &item.kind {
            seq::EventKind::Message(message) => json!({
                "kind": "message", "source": endpoint(message.source), "target": endpoint(message.target),
                "label": message.label, "line": line(message.line), "head": head(message.head),
                "parallel": message.parallel.map(|id| id.0),
                "changes": message.changes.iter().map(change).collect::<Vec<_>>(),
            }),
            seq::EventKind::Activation(activation) => json!({
                "kind": "activation", "change": change(activation),
            }),
            seq::EventKind::Alternative(alternative) => json!({
                "kind": "alternative", "branches": alternative.branches.iter().map(|id| id.0).collect::<Vec<_>>(),
                "end": alternative.end.as_ref().map(origin),
            }),
        };
        json!({"id": id, "branch": item.branch.0, "origin": origin(&item.origin), "fact": fact})
    }).collect();
    let branches: Vec<_> = model
        .branches
        .iter()
        .enumerate()
        .map(|(id, item)| {
            json!({
                "id": id, "label": item.label, "origin": item.origin.as_ref().map(origin),
                "events": item.events.iter().map(|id| id.0).collect::<Vec<_>>(),
            })
        })
        .collect();
    let activations: Vec<_> = model
        .activations
        .iter()
        .enumerate()
        .map(|(id, item)| {
            json!({
                "id": id, "participant": item.participant.0, "start": item.start.0,
                "end": item.end.map(|id| id.0), "depth": item.depth,
            })
        })
        .collect();
    let parallel: Vec<_> = model.parallel_groups.iter().enumerate().map(|(id, item)| json!({
        "id": id, "branch": item.branch.0, "events": item.events.iter().map(|id| id.0).collect::<Vec<_>>(),
    })).collect();
    json!({
        "kind": "sequence", "root_branch": seq::Model::ROOT.0, "participants": participants,
        "events": events, "branches": branches, "activations": activations, "parallel_groups": parallel,
    })
}

fn endpoint(endpoint: seq::Endpoint) -> Value {
    match endpoint {
        seq::Endpoint::Participant(id) => json!({"kind": "participant", "id": id.0}),
        seq::Endpoint::External(value) => json!({"kind": "external", "side": side(value)}),
    }
}

fn change(change: &seq::ActivationChange) -> Value {
    json!({"participant": change.participant.0, "kind": activation_kind(change.kind)})
}

pub(super) fn participant_kind(value: seq::ParticipantKind) -> &'static str {
    use seq::ParticipantKind::*;
    match value {
        Participant => "participant",
        Actor => "actor",
        Boundary => "boundary",
        Control => "control",
        Entity => "entity",
        Database => "database",
        Collections => "collections",
        Queue => "queue",
    }
}

pub(super) fn side(value: seq::Side) -> &'static str {
    match value {
        seq::Side::Left => "left",
        seq::Side::Right => "right",
    }
}

pub(super) fn line(value: seq::LineStyle) -> &'static str {
    match value {
        seq::LineStyle::Solid => "solid",
        seq::LineStyle::Dashed => "dashed",
    }
}

pub(super) fn head(value: seq::ArrowHead) -> &'static str {
    match value {
        seq::ArrowHead::Filled => "filled",
        seq::ArrowHead::Open => "open",
    }
}

pub(super) fn activation_kind(value: seq::ActivationKind) -> &'static str {
    match value {
        seq::ActivationKind::Start => "start",
        seq::ActivationKind::End => "end",
    }
}
