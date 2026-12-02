//! Hierarchical states and ordered, directed transitions.

use diagrs_core::{
    inspection::{origin, PayloadSchema, Projection},
    Family, Origin,
};
use serde_json::json;

#[cfg(feature = "state-presentation")]
mod presentation;
#[cfg(feature = "state-presentation")]
pub use presentation::StateObject;

pub struct StateMachine;

impl Family for StateMachine {
    const KEY: &'static str = "diagrs.state";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(Projection::new(
            PayloadSchema::built_in_v2("urn:diagrs:state:1").expect("built-in schema URI"),
            |model, _| {
                let states: Vec<_> = model.states.iter().map(|state| json!({
                    "name": state.name, "alias": state.alias, "parent": state.parent.map(|id| id.0),
                    "implicit": state.implicit, "origin": origin(&state.origin),
                })).collect();
                let transitions: Vec<_> = model.transitions.iter().map(|transition| json!({
                    "from": boundary(transition.from), "to": boundary(transition.to),
                    "event": transition.event, "guard": transition.guard, "action": transition.action,
                    "origin": origin(&transition.origin),
                })).collect();
                json!({"kind": "state", "states": states, "transitions": transitions})
            },
        ))
    }
}

fn boundary(endpoint: Endpoint) -> serde_json::Value {
    match endpoint {
        Endpoint::State(id) => json!({"kind": "state", "id": id.0}),
        Endpoint::Initial(scope) => json!({"kind": "initial", "scope": scope.map(|id| id.0)}),
        Endpoint::Final(scope) => json!({"kind": "final", "scope": scope.map(|id| id.0)}),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StateId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Endpoint {
    State(StateId),
    Initial(Option<StateId>),
    Final(Option<StateId>),
}

/// Endpoint paint and visibility use model identity because one command can introduce
/// two implicit states with the same source origin.
#[derive(Clone, Debug, Default)]
pub struct Presentation {
    pub uml: diagrs_core::UmlPresentation,
    pub hidden_states: std::collections::HashSet<StateId>,
    pub endpoint_fills: std::collections::HashMap<Endpoint, diagrs_core::Styled<[u8; 3]>>,
    pub initial_style: Option<diagrs_core::ElementStyle>,
    pub final_style: Option<diagrs_core::ElementStyle>,
}

#[derive(Clone, Debug)]
pub struct State {
    pub name: String,
    pub alias: Option<String>,
    pub parent: Option<StateId>,
    pub implicit: bool,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Transition {
    pub from: Endpoint,
    pub to: Endpoint,
    pub event: Option<String>,
    pub guard: Option<String>,
    pub action: Option<String>,
    pub origin: Origin,
}

impl Transition {
    pub fn label(&self) -> String {
        let mut label = self.event.clone().unwrap_or_default();
        if let Some(guard) = &self.guard {
            if !label.is_empty() {
                label.push(' ');
            }
            label.push_str(&format!("[{guard}]"));
        }
        if let Some(action) = &self.action {
            if !label.is_empty() {
                label.push(' ');
            }
            label.push_str(&format!("/ {action}"));
        }
        label
    }
}

/// State IDs index the inventory. Transitions follow authored order.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub states: Vec<State>,
    pub transitions: Vec<Transition>,
}

impl Model {
    pub fn children(&self, parent: Option<StateId>) -> impl Iterator<Item = (StateId, &State)> {
        self.states
            .iter()
            .enumerate()
            .filter_map(move |(index, state)| {
                (state.parent == parent).then_some((StateId(index), state))
            })
    }

    pub fn outgoing(&self, endpoint: Endpoint) -> impl Iterator<Item = &Transition> {
        self.transitions
            .iter()
            .filter(move |edge| edge.from == endpoint)
    }
}
