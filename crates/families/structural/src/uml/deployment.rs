//! Deployment nodes, nested artifacts and connections across boundaries.

use diagrs_core::{inspection::Projection, Family, Origin};

use super::{inspection, Graph, Id};

pub struct Deployment;

impl Family for Deployment {
    const KEY: &'static str = "diagrs.structural.deployment";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(inspection::projection(inspection::deployment))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElementKind {
    Node,
    Artifact,
}

pub type ElementId = Id<ElementKind>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationKind {
    Connection,
    DirectedConnection,
}

pub type RelationId = Id<RelationKind>;

#[derive(Debug, Default)]
pub struct Model {
    graph: Graph<ElementKind, RelationKind>,
}

impl Model {
    pub fn graph(&self) -> &Graph<ElementKind, RelationKind> {
        &self.graph
    }

    /// A node or artifact may be deployed in a previously declared node.
    pub fn add_element(
        &mut self,
        kind: ElementKind,
        name: String,
        alias: Option<String>,
        parent: Option<ElementId>,
        origin: Origin,
    ) -> Option<ElementId> {
        if let Some(parent) = parent {
            if self.graph.element(parent)?.kind != ElementKind::Node {
                return None;
            }
        }
        Some(self.graph.add_element(kind, name, alias, parent, origin))
    }

    /// Connects two resolved nodes or artifacts, even across containment boundaries.
    pub fn add_relation(
        &mut self,
        kind: RelationKind,
        from: ElementId,
        to: ElementId,
        label: Option<String>,
        origin: Origin,
    ) -> Option<RelationId> {
        self.graph.add_relation(kind, from, to, label, origin)
    }
}
