use diagrs_core::inspection::{origin, InspectionVersion};
use serde_json::{json, Value};

use crate as seq;

pub(crate) fn project(model: &seq::Model, version: InspectionVersion) -> Value {
    let participants: Vec<_> = model.participants.iter().enumerate().map(|(id, item)| json!({
        "id": id, "name": item.name, "alias": item.alias, "kind": participant_kind(item.kind),
        "implicit": item.implicit, "origin": origin(&item.origin),
    })).collect();
    let events: Vec<_> = model.events.iter().enumerate().map(|(id, item)| {
        let fact = if let Some((kind, fragment)) = item.kind.fragment() {
            let mut value = json!({
                "kind": fragment_kind(kind),
                "branches": fragment.branches.iter().map(|id| id.0).collect::<Vec<_>>(),
                "end": fragment.end.as_ref().map(origin),
            });
            if fragment.parallel {
                value["parallel"] = json!(true);
            }
            value
        } else { match &item.kind {
            seq::EventKind::Message(message) => {
                let mut value = json!({
                "kind": "message", "source": endpoint(message.source), "target": endpoint(message.target),
                "label": message.label, "line": line(message.line), "head": head(message.head),
                "parallel": message.parallel.map(|id| id.0),
                "changes": message.changes.iter().map(change).collect::<Vec<_>>(),
                });
                if let Some(details) = arrow_details(message.arrow_details) {
                    value["arrow_details"] = details;
                }
                value
            },
            seq::EventKind::Divider { label } => json!({"kind": "divider", "label": label}),
            seq::EventKind::Activation(activation) => json!({
                "kind": "activation", "change": change(activation),
            }),
            _ => unreachable!("fragment events were projected above"),
        }};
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
    let mut projection = json!({
        "kind": "sequence", "root_branch": seq::Model::ROOT.0, "participants": participants,
        "events": events, "branches": branches, "activations": activations, "parallel_groups": parallel,
    });
    if version == InspectionVersion::V1 {
        return projection;
    }
    if !model.participant_order.is_empty() {
        projection["participant_order"] = json!(model
            .participant_order
            .iter()
            .map(|id| id.0)
            .collect::<Vec<_>>());
    }
    if !model.participant_boxes.is_empty() {
        projection["participant_boxes"] = json!(model
            .participant_boxes
            .iter()
            .enumerate()
            .map(|(id, group)| {
                json!({
                    "id": id, "label": group.label, "parent": group.parent.map(|id| id.0),
                    "members": group.members.iter().map(|id| id.0).collect::<Vec<_>>(),
                    "origin": origin(&group.origin), "end": group.end.as_ref().map(origin),
                })
            })
            .collect::<Vec<_>>());
    }
    projection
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

fn fragment_kind(kind: seq::FragmentKind) -> &'static str {
    match kind {
        seq::FragmentKind::Alternative => "alternative",
        seq::FragmentKind::Optional => "optional",
        seq::FragmentKind::Loop => "loop",
        seq::FragmentKind::Group => "group",
        seq::FragmentKind::Parallel => "parallel",
        seq::FragmentKind::Parallel2 => "parallel2",
        seq::FragmentKind::Break => "break",
        seq::FragmentKind::Critical => "critical",
        seq::FragmentKind::Partition => "partition",
    }
}

pub fn participant_kind(value: seq::ParticipantKind) -> &'static str {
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

pub fn side(value: seq::Side) -> &'static str {
    match value {
        seq::Side::Left => "left",
        seq::Side::Right => "right",
    }
}

pub fn line(value: seq::LineStyle) -> &'static str {
    match value {
        seq::LineStyle::Solid => "solid",
        seq::LineStyle::Dashed => "dashed",
    }
}

pub fn head(value: seq::ArrowHead) -> &'static str {
    match value {
        seq::ArrowHead::Filled => "filled",
        seq::ArrowHead::Open => "open",
    }
}

pub fn activation_kind(value: seq::ActivationKind) -> &'static str {
    match value {
        seq::ActivationKind::Start => "start",
        seq::ActivationKind::End => "end",
        seq::ActivationKind::Create => "create",
        seq::ActivationKind::Destroy => "destroy",
    }
}

pub fn arrow_details(value: seq::ArrowDetails) -> Option<Value> {
    use seq::{ArrowMark, ArrowPart};
    (value != seq::ArrowDetails::default()).then(|| {
        let mark = |mark| match mark {
            ArrowMark::None => "none",
            ArrowMark::Filled => "filled",
            ArrowMark::Open => "open",
            ArrowMark::Cross => "cross",
        };
        let part = match value.part {
            ArrowPart::Full => "full",
            ArrowPart::Upper => "upper",
            ArrowPart::Lower => "lower",
        };
        let mut details = json!({
            "source": mark(value.source),
            "target": value.target.map(mark),
            "source_circle": value.source_circle,
            "target_circle": value.target_circle,
            "part": part,
            "short": value.short,
        });
        if value.bidirectional {
            details["bidirectional"] = json!(true);
        }
        if value.inclination > 0 {
            details["inclination"] = json!(value.inclination);
        }
        details
    })
}
