//! Object instances, field values and resolved instance links.

use diagrs_core::{inspection::Projection, Family, Origin};

use super::{inspection, Graph, Id};

pub struct Object;

impl Family for Object {
    const KEY: &'static str = "diagrs.structural.object";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(inspection::projection(inspection::object))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElementKind {
    Instance,
}

pub type ObjectId = Id<ElementKind>;

#[derive(Debug)]
pub struct Field {
    pub owner: ObjectId,
    pub name: String,
    /// Value text supplied by the frontend, including an explicit empty value.
    pub value: String,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationKind {
    Link,
    DirectedLink,
}

pub type RelationId = Id<RelationKind>;

#[derive(Debug, Default)]
pub struct Model {
    graph: Graph<ElementKind, RelationKind>,
    fields: Vec<Field>,
}

impl Model {
    pub fn graph(&self) -> &Graph<ElementKind, RelationKind> {
        &self.graph
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub fn fields_of(&self, owner: ObjectId) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(move |field| field.owner == owner)
    }

    pub fn add_object(&mut self, name: String, alias: Option<String>, origin: Origin) -> ObjectId {
        self.graph
            .add_element(ElementKind::Instance, name, alias, None, origin)
    }

    pub fn add_field(
        &mut self,
        owner: ObjectId,
        name: String,
        value: String,
        origin: Origin,
    ) -> bool {
        if self.graph.element(owner).is_none() {
            return false;
        }
        self.fields.push(Field {
            owner,
            name,
            value,
            origin,
        });
        true
    }

    pub fn add_relation(
        &mut self,
        kind: RelationKind,
        from: ObjectId,
        to: ObjectId,
        label: Option<String>,
        origin: Origin,
    ) -> Option<RelationId> {
        self.graph.add_relation(kind, from, to, label, origin)
    }
}
