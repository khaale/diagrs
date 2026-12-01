//! Classifiers, owned members and resolved classifier relationships.

use diagrs_core::{inspection::Projection, Family, Origin};

use super::{inspection, Graph, Id};

pub struct Class;

impl Family for Class {
    const KEY: &'static str = "diagrs.structural.class";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(inspection::projection(inspection::class))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClassifierKind {
    Class,
    Interface,
}

pub type ClassifierId = Id<ClassifierKind>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemberKind {
    Attribute,
    Operation,
}

pub type MemberId = Id<MemberKind>;

#[derive(Debug)]
pub struct Member {
    pub id: MemberId,
    pub owner: ClassifierId,
    pub kind: MemberKind,
    pub name: String,
    /// Optional attribute type or operation return type as supplied by the frontend.
    pub type_name: Option<String>,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationKind {
    /// From the specialized classifier to the general classifier of the same kind.
    Inheritance,
    /// From a class to the interface it implements.
    Realization,
    /// The endpoints are ordered for inspection. The association has no direction.
    Association,
    /// From the source classifier to the navigable target.
    DirectedAssociation,
}

pub type RelationId = Id<RelationKind>;

#[derive(Debug, Default)]
pub struct Model {
    graph: Graph<ClassifierKind, RelationKind>,
    members: Vec<Member>,
}

impl Model {
    pub fn graph(&self) -> &Graph<ClassifierKind, RelationKind> {
        &self.graph
    }

    pub fn members(&self) -> &[Member] {
        &self.members
    }

    pub fn member(&self, id: MemberId) -> Option<&Member> {
        self.members.get(id.0)
    }

    pub fn members_of(&self, owner: ClassifierId) -> impl Iterator<Item = &Member> {
        self.members
            .iter()
            .filter(move |member| member.owner == owner)
    }

    pub fn add_classifier(
        &mut self,
        kind: ClassifierKind,
        name: String,
        alias: Option<String>,
        origin: Origin,
    ) -> ClassifierId {
        self.graph.add_element(kind, name, alias, None, origin)
    }

    pub fn add_member(
        &mut self,
        owner: ClassifierId,
        kind: MemberKind,
        name: String,
        type_name: Option<String>,
        origin: Origin,
    ) -> Option<MemberId> {
        self.graph.element(owner)?;
        let id = Id::new(self.members.len());
        self.members.push(Member {
            id,
            owner,
            kind,
            name,
            type_name,
            origin,
        });
        Some(id)
    }

    pub fn add_relation(
        &mut self,
        kind: RelationKind,
        from: ClassifierId,
        to: ClassifierId,
        label: Option<String>,
        origin: Origin,
    ) -> Option<RelationId> {
        let source = self.graph.element(from)?.kind;
        let target = self.graph.element(to)?.kind;
        let valid = match kind {
            RelationKind::Inheritance => source == target,
            RelationKind::Realization => {
                source == ClassifierKind::Class && target == ClassifierKind::Interface
            }
            RelationKind::Association | RelationKind::DirectedAssociation => true,
        };
        if !valid {
            return None;
        }
        self.graph.add_relation(kind, from, to, label, origin)
    }
}
