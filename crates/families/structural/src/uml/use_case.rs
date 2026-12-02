//! Actors, use cases, system boundaries and use case relationships.

use diagrs_core::{inspection::Projection, Family, Origin};

use super::{inspection, Graph, Id};

pub struct UseCase;

impl Family for UseCase {
    const KEY: &'static str = "diagrs.structural.use-case";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(inspection::projection(inspection::use_case))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElementKind {
    Actor,
    UseCase,
    Boundary,
}

pub type ElementId = Id<ElementKind>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationKind {
    /// An undirected association between an actor and a use case.
    Association,
    /// A navigable association from its authored source to the target.
    DirectedAssociation,
    /// From the base use case to the included use case.
    Include,
    /// From the extending use case to the extended use case.
    Extend,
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

    /// Use cases and nested boundaries may belong to a declared system boundary.
    pub fn add_element(
        &mut self,
        kind: ElementKind,
        name: String,
        alias: Option<String>,
        parent: Option<ElementId>,
        origin: Origin,
    ) -> Option<ElementId> {
        if let Some(parent) = parent {
            if !matches!(kind, ElementKind::UseCase | ElementKind::Boundary)
                || self.graph.element(parent)?.kind != ElementKind::Boundary
            {
                return None;
            }
        }
        Some(self.graph.add_element(kind, name, alias, parent, origin))
    }

    pub fn add_relation(
        &mut self,
        kind: RelationKind,
        from: ElementId,
        to: ElementId,
        label: Option<String>,
        origin: Origin,
    ) -> Option<RelationId> {
        use ElementKind::{Actor, UseCase};
        let endpoints = (self.graph.element(from)?.kind, self.graph.element(to)?.kind);
        let valid = match kind {
            RelationKind::Association | RelationKind::DirectedAssociation => {
                matches!(endpoints, (Actor, UseCase) | (UseCase, Actor))
            }
            RelationKind::Include | RelationKind::Extend => endpoints == (UseCase, UseCase),
        };
        if !valid {
            return None;
        }
        self.graph.add_relation(kind, from, to, label, origin)
    }
}
