use diagrs::sequence::{ActivationKind, BranchId, Endpoint, Model, ParticipantId, Side};
use serde_json::{json, Value};

fn key(model: &Model, id: ParticipantId) -> &str {
    let participant = model.participant(id).unwrap();
    participant.alias.as_deref().unwrap_or(&participant.name)
}

pub fn endpoint(model: &Model, endpoint: Endpoint) -> &str {
    match endpoint {
        Endpoint::Participant(id) => key(model, id),
        Endpoint::External(Side::Left) => "external:left",
        Endpoint::External(Side::Right) => "external:right",
    }
}

pub fn participants(model: &Model) -> Value {
    Value::Object(
        model
            .participants()
            .map(|(id, participant)| {
                (
                    key(model, id).to_owned(),
                    json!({ "name": participant.name }),
                )
            })
            .collect(),
    )
}

pub fn messages(model: &Model, branch: BranchId) -> Value {
    Value::Array(
        model
            .messages_in(branch)
            .map(|(_, message, _)| {
                let mut fact = json!({
                    "source": endpoint(model, message.source),
                    "target": endpoint(model, message.target),
                    "label": message.label,
                });
                for change in &message.changes {
                    let field = match change.kind {
                        ActivationKind::Start => "activates",
                        ActivationKind::End => "deactivates",
                        ActivationKind::Create => "creates",
                        ActivationKind::Destroy => "destroys",
                    };
                    fact[field] = json!(key(model, change.participant));
                }
                fact
            })
            .collect(),
    )
}

pub fn activations(model: &Model) -> Value {
    Value::Array(
        model
            .activations
            .iter()
            .map(|activation| {
                json!({
                    "participant": key(model, activation.participant),
                    "start": activation.start.0,
                    "end": activation.end.map(|id| id.0),
                    "depth": activation.depth,
                })
            })
            .collect(),
    )
}
