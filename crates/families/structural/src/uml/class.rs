//! Classifiers, owned members and resolved classifier relationships.

use std::collections::HashMap;

use diagrs_core::{inspection::Projection, Family, Origin};

use super::{inspection, Graph, Id, Relation};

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
    Entity,
    Component,
    Rectangle,
    Queue,
    State,
    Agent,
    Action,
    Database,
    Node,
    Object,
    Map,
}

impl ClassifierKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::AbstractClass => "abstract_class",
            Self::Interface => "interface",
            Self::Enum => "enum",
            Self::Entity => "entity",
            Self::Component => "component",
            Self::Rectangle => "rectangle",
            Self::Queue => "queue",
            Self::State => "state",
            Self::Agent => "agent",
            Self::Action => "action",
            Self::Database => "database",
            Self::Node => "node",
            Self::Object => "object",
            Self::Map => "map",
        }
    }
}

pub type ClassifierId = Id<ClassifierKind>;

pub type PackageId = Id<Package>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnclosureKind {
    Database,
    Node,
    Rectangle,
    Component,
}

impl EnclosureKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Database => "database",
            Self::Node => "node",
            Self::Rectangle => "rectangle",
            Self::Component => "component",
        }
    }
}

#[derive(Debug)]
pub struct Package {
    pub id: PackageId,
    pub name: String,
    pub alias: Option<String>,
    pub parent: Option<PackageId>,
    pub enclosure: Option<EnclosureKind>,
    pub origin: Origin,
    /// Authored commands that reopen this package, in source order.
    pub reopened: Vec<Origin>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemberKind {
    Attribute,
    Operation,
    EnumLiteral,
    Separator,
    TextRow,
    MapEntry,
    ObjectField,
}

impl MemberKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Attribute => "attribute",
            Self::Operation => "operation",
            Self::EnumLiteral => "enum_literal",
            Self::Separator => "separator",
            Self::TextRow => "text_row",
            Self::MapEntry => "map_entry",
            Self::ObjectField => "object_field",
        }
    }
}

pub type MemberId = Id<MemberKind>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SectionRule {
    Solid,
    Dotted,
    Double,
    Thin,
}

impl SectionRule {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Dotted => "dotted",
            Self::Double => "double",
            Self::Thin => "thin",
        }
    }
}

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

#[derive(Clone, Debug, Default)]
pub struct MemberDetails {
    pub value: Option<String>,
    pub required: bool,
    pub stereotypes: Vec<String>,
    pub is_static: bool,
    pub is_abstract: bool,
    pub section_rule: Option<SectionRule>,
}

#[derive(Clone, Debug)]
pub struct Spot {
    pub letter: char,
    pub color: [u8; 3],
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
    pub details: MemberDetails,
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
    BidirectionalAssociation,
    /// From the whole to the part.
    Composition,
    /// From the aggregate to the part.
    Aggregation,
    /// Information Engineering relation in authored endpoint order.
    EntityRelationship,
}

impl RelationKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inheritance => "inheritance",
            Self::Realization => "realization",
            Self::Association => "association",
            Self::DirectedAssociation => "directed_association",
            Self::BidirectionalAssociation => "bidirectional_association",
            Self::Composition => "composition",
            Self::Aggregation => "aggregation",
            Self::EntityRelationship => "entity_relationship",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cardinality {
    ZeroOrOne,
    ExactlyOne,
    ZeroOrMany,
    OneOrMany,
    Many,
}

impl Cardinality {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ZeroOrOne => "zero_or_one",
            Self::ExactlyOne => "exactly_one",
            Self::ZeroOrMany => "zero_or_many",
            Self::OneOrMany => "one_or_many",
            Self::Many => "many",
        }
    }
}

#[derive(Debug, Default)]
pub struct EndpointDetails {
    /// PlantUML endpoint text is free-form (for example `1..*` or `many`).
    pub multiplicity: Option<String>,
    pub cardinality: Option<Cardinality>,
    pub member: Option<String>,
}

#[derive(Debug, Default)]
pub struct RelationDetails {
    pub from: EndpointDetails,
    pub to: EndpointDetails,
}

pub type RelationId = Id<RelationKind>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Endpoint {
    Classifier(ClassifierId),
    Package(PackageId),
}

impl From<Endpoint> for diagrs_core::UmlNodeKey {
    fn from(endpoint: Endpoint) -> Self {
        match endpoint {
            Endpoint::Classifier(id) => id.into(),
            Endpoint::Package(id) => Self::Package(id.index()),
        }
    }
}

pub type EnclosureRelationId = Id<EnclosureRelation>;

#[derive(Debug)]
pub struct EnclosureRelation {
    pub id: EnclosureRelationId,
    pub kind: RelationKind,
    pub from: Endpoint,
    pub to: Endpoint,
    pub label: Option<String>,
    pub origin: Origin,
}

#[derive(Debug)]
enum LinkId {
    Classifier(RelationId),
    Enclosure(EnclosureRelationId),
}

pub enum Link<'a> {
    Classifier(&'a Relation<ClassifierKind, RelationKind>),
    Enclosure(&'a EnclosureRelation),
}

#[derive(Debug, Default)]
pub struct Model {
    graph: Graph<ClassifierKind, RelationKind>,
    members: Vec<Member>,
    packages: Vec<Package>,
    package_names: HashMap<(Option<PackageId>, String), PackageId>,
    membership: Vec<Option<PackageId>>,
    spots: HashMap<ClassifierId, Spot>,
    stereotypes: HashMap<ClassifierId, Vec<String>>,
    relation_details: HashMap<RelationId, RelationDetails>,
    enclosure_relations: Vec<EnclosureRelation>,
    links: Vec<LinkId>,
}

impl Model {
    pub fn graph(&self) -> &Graph<ClassifierKind, RelationKind> {
        &self.graph
    }

    pub fn enclosure_relations(&self) -> &[EnclosureRelation] {
        &self.enclosure_relations
    }

    /// Classifier and enclosure relationships in construction order.
    pub fn links(&self) -> impl Iterator<Item = Link<'_>> {
        self.links.iter().map(|link| match *link {
            LinkId::Classifier(id) => Link::Classifier(&self.graph.relations()[id.0]),
            LinkId::Enclosure(id) => Link::Enclosure(&self.enclosure_relations[id.0]),
        })
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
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

    pub fn stereotypes(&self, classifier: ClassifierId) -> &[String] {
        self.stereotypes.get(&classifier).map_or(&[], Vec::as_slice)
    }

    pub fn set_stereotypes(&mut self, classifier: ClassifierId, stereotypes: Vec<String>) {
        if self.graph.element(classifier).is_some() && !stereotypes.is_empty() {
            self.stereotypes.insert(classifier, stereotypes);
        }
    }

    pub fn spot(&self, classifier: ClassifierId) -> Option<&Spot> {
        self.spots.get(&classifier)
    }

    pub fn set_spot(&mut self, classifier: ClassifierId, spot: Spot) {
        if self.graph.element(classifier).is_some() {
            self.spots.insert(classifier, spot);
        }
    }

    pub fn relation_details(&self, id: RelationId) -> Option<&RelationDetails> {
        self.relation_details.get(&id)
    }

    pub fn set_relation_details(&mut self, id: RelationId, details: RelationDetails) {
        if self.graph.relation(id).is_some() {
            self.relation_details.insert(id, details);
        }
    }

    pub fn set_member_details(&mut self, id: MemberId, details: MemberDetails) {
        if let Some(member) = self.members.get_mut(id.0) {
            member.details = details;
        }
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
        self.add_package_with_enclosure(name, alias, parent, None, origin)
    }

    pub fn add_package_with_enclosure(
        &mut self,
        name: String,
        alias: Option<String>,
        parent: Option<PackageId>,
        enclosure: Option<EnclosureKind>,
        origin: Origin,
    ) -> Option<PackageId> {
        if let Some(parent) = parent {
            self.package(parent)?;
        }
        let key = (parent, alias.as_ref().unwrap_or(&name).clone());
        if let Some(&id) = self.package_names.get(&key) {
            if enclosure != self.packages[id.0].enclosure {
                return None;
            }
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
            enclosure,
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
            details: MemberDetails::default(),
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
                    || (source == ClassifierKind::Entity && target == ClassifierKind::Entity)
            }
            RelationKind::Realization => is_class(source) && target == ClassifierKind::Interface,
            RelationKind::Association
            | RelationKind::DirectedAssociation
            | RelationKind::BidirectionalAssociation
            | RelationKind::Composition
            | RelationKind::Aggregation
            | RelationKind::EntityRelationship => true,
        };
        if !valid {
            return None;
        }
        let id = self.graph.add_relation(kind, from, to, label, origin)?;
        self.links.push(LinkId::Classifier(id));
        Some(id)
    }

    pub fn add_enclosure_relation(
        &mut self,
        kind: RelationKind,
        from: Endpoint,
        to: Endpoint,
        label: Option<String>,
        origin: Origin,
    ) -> Option<EnclosureRelationId> {
        let exists = |endpoint| match endpoint {
            Endpoint::Classifier(id) => self.graph.element(id).is_some(),
            Endpoint::Package(id) => self.package(id).is_some_and(|p| p.enclosure.is_some()),
        };
        if !matches!(
            kind,
            RelationKind::Association
                | RelationKind::DirectedAssociation
                | RelationKind::BidirectionalAssociation
        ) || matches!(
            (from, to),
            (Endpoint::Classifier(_), Endpoint::Classifier(_))
        ) || !exists(from)
            || !exists(to)
        {
            return None;
        }
        let id = Id::new(self.enclosure_relations.len());
        self.enclosure_relations.push(EnclosureRelation {
            id,
            kind,
            from,
            to,
            label,
            origin,
        });
        self.links.push(LinkId::Enclosure(id));
        Some(id)
    }
}
