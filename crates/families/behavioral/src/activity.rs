//! Directed control flow with ordered exits from each decision.

use diagrs_core::{
    inspection::{origin, PayloadSchema, Projection},
    Family, Origin,
};
use serde_json::json;

pub struct Activity;

impl Family for Activity {
    const KEY: &'static str = "diagrs.activity";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(Projection::new(
            PayloadSchema::built_in_v2("urn:diagrs:activity:1").expect("built-in schema URI"),
            |model, _| {
                let nodes: Vec<_> = model
                    .nodes
                    .iter()
                    .map(|node| {
                        let fact = match &node.kind {
                            NodeKind::Start => json!({"kind": "start"}),
                            NodeKind::Action(label) => json!({"kind": "action", "label": label}),
                            NodeKind::Decision(condition) => {
                                json!({"kind": "decision", "condition": condition})
                            }
                            NodeKind::Merge => json!({"kind": "merge"}),
                            NodeKind::End => json!({"kind": "end"}),
                        };
                        json!({"fact": fact, "origin": origin(&node.origin)})
                    })
                    .collect();
                let flows: Vec<_> = model
                    .flows
                    .iter()
                    .map(|flow| {
                        json!({
                            "from": flow.from.0, "to": flow.to.0, "label": flow.label,
                            "origin": origin(&flow.origin),
                            "label_origin": flow.label_origin.as_ref().map(origin),
                        })
                    })
                    .collect();
                json!({"kind": "activity", "nodes": nodes, "flows": flows})
            },
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct NodeId(pub usize);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Start,
    Action(String),
    Decision(String),
    /// Rejoins alternative flows.
    Merge,
    End,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Flow {
    pub from: NodeId,
    pub to: NodeId,
    pub label: Option<String>,
    pub origin: Origin,
    pub label_origin: Option<Origin>,
}

/// Node IDs index the inventory. Flows follow branch order.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub nodes: Vec<Node>,
    pub flows: Vec<Flow>,
}

impl Model {
    pub fn outgoing(&self, id: NodeId) -> impl Iterator<Item = &Flow> {
        self.flows.iter().filter(move |flow| flow.from == id)
    }

    pub fn incoming(&self, id: NodeId) -> impl Iterator<Item = &Flow> {
        self.flows.iter().filter(move |flow| flow.to == id)
    }
}

/// Resolved visual properties supplied by a frontend or another model producer.
#[derive(Clone, Debug, Default)]
pub struct Presentation {
    pub document: diagrs_core::DocumentPresentation<NodeId>,
    pub canvas: Option<diagrs_core::Styled<[u8; 3]>>,
    pub canvas_decoration: diagrs_core::CanvasDecoration,
    pub initial: diagrs_core::ElementStyle,
    pub stop: diagrs_core::ElementStyle,
    pub end: diagrs_core::ElementStyle,
    pub stop_markers: std::collections::BTreeSet<NodeId>,
    pub crossed_markers: std::collections::BTreeSet<NodeId>,
    pub action: diagrs_core::ElementStyle,
    pub diamond: diagrs_core::ElementStyle,
    pub arrow: diagrs_core::ElementStyle,
    pub flows: std::collections::BTreeMap<usize, diagrs_core::ElementStyle>,
    pub rich_nodes: std::collections::BTreeMap<NodeId, diagrs_core::rich_text::RichDocument>,
    pub rich_flows: std::collections::BTreeMap<usize, diagrs_core::rich_text::RichDocument>,
}

#[cfg(feature = "presentation")]
pub mod presentation;
