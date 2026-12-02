//! Source-linked structural UML domains for analysis-only consumers.

use std::{fmt, hash, marker::PhantomData};

use diagrs_core::Origin;

pub mod class;
pub mod deployment;
pub mod object;
pub mod use_case;

mod inspection;

/// An append-only, typed index local to one model. Pass it back to the model
/// that issued it.
pub struct Id<K>(pub(crate) usize, PhantomData<fn() -> K>);

impl<K> Id<K> {
    fn new(index: usize) -> Self {
        Self(index, PhantomData)
    }

    /// The index within this ID's model inventory.
    pub fn index(self) -> usize {
        self.0
    }
}

impl<K> From<Id<K>> for diagrs_core::UmlNodeKey {
    fn from(id: Id<K>) -> Self {
        Self::Element(id.index())
    }
}

impl<K> Copy for Id<K> {}
impl<K> Clone for Id<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K> PartialEq for Id<K> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl<K> Eq for Id<K> {}
impl<K> hash::Hash for Id<K> {
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl<K> fmt::Debug for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Id").field(&self.0).finish()
    }
}

#[derive(Debug)]
pub struct Element<K> {
    pub id: Id<K>,
    pub kind: K,
    pub name: String,
    pub alias: Option<String>,
    pub parent: Option<Id<K>>,
    pub origin: Origin,
}

#[derive(Debug)]
pub struct Relation<K, R> {
    pub id: Id<R>,
    pub kind: R,
    pub from: Id<K>,
    pub to: Id<K>,
    pub label: Option<String>,
    pub origin: Origin,
}

/// Read-only graph queries shared by the structural UML domains. Each model
/// provides construction methods with its own containment and endpoint rules.
#[derive(Debug)]
pub struct Graph<K, R> {
    elements: Vec<Element<K>>,
    relations: Vec<Relation<K, R>>,
}

impl<K, R> Default for Graph<K, R> {
    fn default() -> Self {
        Self {
            elements: Vec::new(),
            relations: Vec::new(),
        }
    }
}

impl<K, R> Graph<K, R> {
    pub fn elements(&self) -> &[Element<K>] {
        &self.elements
    }

    pub fn element(&self, id: Id<K>) -> Option<&Element<K>> {
        self.elements.get(id.0)
    }

    pub fn relations(&self) -> &[Relation<K, R>] {
        &self.relations
    }

    pub fn relation(&self, id: Id<R>) -> Option<&Relation<K, R>> {
        self.relations.get(id.0)
    }

    /// Lists the immediate parent first, ending at the outermost container.
    pub fn ancestors(&self, id: Id<K>) -> impl Iterator<Item = &Element<K>> {
        std::iter::successors(self.element(id).and_then(|element| element.parent), |id| {
            self.element(*id).and_then(|element| element.parent)
        })
        .filter_map(|id| self.element(id))
    }

    fn add_element(
        &mut self,
        kind: K,
        name: String,
        alias: Option<String>,
        parent: Option<Id<K>>,
        origin: Origin,
    ) -> Id<K> {
        let id = Id::new(self.elements.len());
        self.elements.push(Element {
            id,
            kind,
            name,
            alias,
            parent,
            origin,
        });
        id
    }

    fn add_relation(
        &mut self,
        kind: R,
        from: Id<K>,
        to: Id<K>,
        label: Option<String>,
        origin: Origin,
    ) -> Option<Id<R>> {
        self.element(from)?;
        self.element(to)?;
        let id = Id::new(self.relations.len());
        self.relations.push(Relation {
            id,
            kind,
            from,
            to,
            label,
            origin,
        });
        Some(id)
    }
}
