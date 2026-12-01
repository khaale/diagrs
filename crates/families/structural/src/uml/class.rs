//! Classifiers, owned members and resolved classifier relationships.

use std::collections::HashMap;

use diagrs_core::{inspection::Projection, Family, Origin};

use super::{inspection, Graph, Id};

pub struct Class;

impl Family for Class {
    const KEY: &'static str = "diagrs.structural.class";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(inspection::projection_with_schema(
            include_str!("class-v2.schema.json"),
            inspection::class,
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClassifierKind {
    Class,
    AbstractClass,
    Interface,
    Enum,
}

pub type ClassifierId = Id<ClassifierKind>;

pub type PackageId = Id<Package>;

#[derive(Debug)]
pub struct Package {
    pub id: PackageId,
    pub name: String,
    pub alias: Option<String>,
    pub parent: Option<PackageId>,
    pub origin: Origin,
    /// Authored commands that reopen this package, in source order.
    pub reopened: Vec<Origin>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemberKind {
    Attribute,
    Operation,
    EnumLiteral,
}

pub type MemberId = Id<MemberKind>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    Public,
    Private,
    Protected,
    Package,
}

impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
            Self::Protected => "protected",
            Self::Package => "package",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Parameter {
    pub name: String,
    pub type_name: String,
    pub origin: Origin,
}

#[derive(Debug)]
pub struct Member {
    pub id: MemberId,
    pub owner: ClassifierId,
    pub kind: MemberKind,
    pub name: String,
    /// Optional attribute type or operation return type as supplied by the frontend.
    pub type_name: Option<String>,
    pub visibility: Option<Visibility>,
    /// Ordered operation parameters. Other members have an empty list.
    pub parameters: Vec<Parameter>,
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
    packages: Vec<Package>,
    package_names: HashMap<(Option<PackageId>, String), PackageId>,
    membership: Vec<Option<PackageId>>,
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

    pub fn enum_literals_of(&self, owner: ClassifierId) -> impl Iterator<Item = &Member> {
        self.members_of(owner)
            .filter(|member| member.kind == MemberKind::EnumLiteral)
    }

    pub fn packages(&self) -> &[Package] {
        &self.packages
    }

    pub fn package(&self, id: PackageId) -> Option<&Package> {
        self.packages.get(id.0)
    }

    pub fn package_of(&self, classifier: ClassifierId) -> Option<PackageId> {
        self.membership.get(classifier.0).copied().flatten()
    }

    /// Declares a package within its parent, or reopens the existing identity
    /// with the same scoped alias or name.
    pub fn add_package(
        &mut self,
        name: String,
        alias: Option<String>,
        parent: Option<PackageId>,
        origin: Origin,
    ) -> Option<PackageId> {
        if let Some(parent) = parent {
            self.package(parent)?;
        }
        let key = (parent, alias.as_ref().unwrap_or(&name).clone());
        if let Some(&id) = self.package_names.get(&key) {
            self.packages[id.0].reopened.push(origin);
            return Some(id);
        }
        let id = Id::new(self.packages.len());
        self.package_names.insert(key, id);
        self.packages.push(Package {
            id,
            name,
            alias,
            parent,
            origin,
            reopened: Vec::new(),
        });
        Some(id)
    }

    pub fn add_classifier_in(
        &mut self,
        kind: ClassifierKind,
        name: String,
        alias: Option<String>,
        package: PackageId,
        origin: Origin,
    ) -> Option<ClassifierId> {
        self.package(package)?;
        let id = self.add_classifier(kind, name, alias, origin);
        self.membership[id.0] = Some(package);
        Some(id)
    }

    pub fn add_classifier(
        &mut self,
        kind: ClassifierKind,
        name: String,
        alias: Option<String>,
        origin: Origin,
    ) -> ClassifierId {
        self.membership.push(None);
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
        let classifier = self.graph.element(owner)?;
        if kind == MemberKind::EnumLiteral
            && (classifier.kind != ClassifierKind::Enum || type_name.is_some())
        {
            return None;
        }
        let id = Id::new(self.members.len());
        self.members.push(Member {
            id,
            owner,
            kind,
            name,
            type_name,
            visibility: None,
            parameters: Vec::new(),
            origin,
        });
        Some(id)
    }

    pub fn add_attribute(
        &mut self,
        owner: ClassifierId,
        name: String,
        type_name: Option<String>,
        visibility: Option<Visibility>,
        origin: Origin,
    ) -> Option<MemberId> {
        let id = self.add_member(owner, MemberKind::Attribute, name, type_name, origin)?;
        self.members[id.0].visibility = visibility;
        Some(id)
    }

    pub fn add_operation(
        &mut self,
        owner: ClassifierId,
        name: String,
        result_type: Option<String>,
        visibility: Option<Visibility>,
        parameters: Vec<Parameter>,
        origin: Origin,
    ) -> Option<MemberId> {
        let id = self.add_member(owner, MemberKind::Operation, name, result_type, origin)?;
        self.members[id.0].visibility = visibility;
        self.members[id.0].parameters = parameters;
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
        let is_class = |kind| matches!(kind, ClassifierKind::Class | ClassifierKind::AbstractClass);
        let valid = match kind {
            RelationKind::Inheritance => {
                (is_class(source) && is_class(target))
                    || (source == ClassifierKind::Interface && target == ClassifierKind::Interface)
            }
            RelationKind::Realization => is_class(source) && target == ClassifierKind::Interface,
            RelationKind::Association | RelationKind::DirectedAssociation => true,
        };
        if !valid {
            return None;
        }
        self.graph.add_relation(kind, from, to, label, origin)
    }
}
