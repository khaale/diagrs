//! Object instances, field values and resolved instance links.

use std::collections::HashMap;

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
    Package,
}

pub type ObjectId = Id<ElementKind>;

#[derive(Debug)]
pub struct Field {
    pub owner: ObjectId,
    pub name: String,
    /// Value text supplied by the frontend, including an explicit empty value.
    pub value: String,
    /// Optional authored display when it differs from name = value.
    pub text: Option<String>,
    pub origin: Origin,
}

impl Field {
    pub fn display(&self) -> String {
        self.text
            .clone()
            .unwrap_or_else(|| format!("{} = {}", self.name, self.value))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationKind {
    Link,
    DirectedLink,
    /// From the whole instance to the part.
    Composition,
    /// From the whole instance to the navigable part.
    DirectedComposition,
    /// From the aggregate instance to the part.
    Aggregation,
    /// From the aggregate instance to the navigable part.
    DirectedAggregation,
}

pub type RelationId = Id<RelationKind>;

#[derive(Debug, Default)]
pub struct Model {
    graph: Graph<ElementKind, RelationKind>,
    fields: Vec<Field>,
    multiplicities: HashMap<RelationId, [Option<String>; 2]>,
    endpoint_members: HashMap<RelationId, [Option<String>; 2]>,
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

    pub fn add_object_in(
        &mut self,
        name: String,
        alias: Option<String>,
        parent: ObjectId,
        origin: Origin,
    ) -> Option<ObjectId> {
        (self.graph.element(parent)?.kind == ElementKind::Package).then(|| {
            self.graph
                .add_element(ElementKind::Instance, name, alias, Some(parent), origin)
        })
    }

    pub fn add_package(
        &mut self,
        name: String,
        alias: Option<String>,
        parent: Option<ObjectId>,
        origin: Origin,
    ) -> Option<ObjectId> {
        if let Some(parent) = parent {
            if self.graph.element(parent)?.kind != ElementKind::Package {
                return None;
            }
        }
        let key = alias.as_ref().unwrap_or(&name);
        if let Some(package) = self.graph.elements().iter().find(|element| {
            element.kind == ElementKind::Package
                && element.parent == parent
                && element.alias.as_ref().unwrap_or(&element.name) == key
        }) {
            return Some(package.id);
        }
        Some(
            self.graph
                .add_element(ElementKind::Package, name, alias, parent, origin),
        )
    }

    pub fn add_field(
        &mut self,
        owner: ObjectId,
        name: String,
        value: String,
        origin: Origin,
    ) -> bool {
        self.add_field_with_text(owner, name, value, None, origin)
    }

    pub fn add_field_with_text(
        &mut self,
        owner: ObjectId,
        name: String,
        value: String,
        text: Option<String>,
        origin: Origin,
    ) -> bool {
        if !self
            .graph
            .element(owner)
            .is_some_and(|element| element.kind == ElementKind::Instance)
        {
            return false;
        }
        self.fields.push(Field {
            owner,
            name,
            value,
            text,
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
        if self.graph.element(from)?.kind != ElementKind::Instance
            || self.graph.element(to)?.kind != ElementKind::Instance
        {
            return None;
        }
        self.graph.add_relation(kind, from, to, label, origin)
    }

    /// The two end labels in semantic (whole to part for composition) order.
    pub fn multiplicities(&self, id: RelationId) -> Option<&[Option<String>; 2]> {
        self.multiplicities.get(&id)
    }

    pub fn set_multiplicities(&mut self, id: RelationId, labels: [Option<String>; 2]) {
        if self.graph.relation(id).is_none() {
            return;
        }
        if labels.iter().any(Option::is_some) {
            self.multiplicities.insert(id, labels);
        } else {
            self.multiplicities.remove(&id);
        }
    }

    /// Authored member qualifiers in semantic endpoint order. A qualifier can
    /// name an absent field while the relationship still resolves to its owner.
    pub fn endpoint_members(&self, id: RelationId) -> Option<&[Option<String>; 2]> {
        self.endpoint_members.get(&id)
    }

    pub fn set_endpoint_members(&mut self, id: RelationId, members: [Option<String>; 2]) {
        if self.graph.relation(id).is_none() {
            return;
        }
        let members = members.map(|member| member.filter(|name| !name.is_empty()));
        if members.iter().any(Option::is_some) {
            self.endpoint_members.insert(id, members);
        } else {
            self.endpoint_members.remove(&id);
        }
    }
}
