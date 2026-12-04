//! Family-owned component inventory and relationship queries.

use diagrs_core::{Family, Origin};

pub struct Structural;

mod inspection;

pub mod uml;

impl Family for Structural {
    const KEY: &'static str = "diagrs.structural";
    type Model = Model;

    fn model_projector() -> Option<diagrs_core::inspection::Projection<Model>> {
        use diagrs_core::inspection::{PayloadSchema, Projection};
        Some(Projection::new(
            PayloadSchema::built_in("urn:diagrs:structural:1", "urn:diagrs:structural:1")
                .expect("built-in schema URI"),
            inspection::project,
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ElementId(usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortKind {
    Bidirectional,
    Input,
    Output,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElementKind {
    Package,
    Component,
    Rectangle,
    Interface,
    Symbol(Symbol),
    Port(PortKind),
}

impl ElementKind {
    pub fn can_contain(self) -> bool {
        match self {
            Self::Package | Self::Component | Self::Rectangle => true,
            Self::Symbol(symbol) => symbol.can_contain(),
            _ => false,
        }
    }
}

/// Shapes in a component inventory with their own notation and presentation identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Symbol {
    Action,
    Actor,
    ActorBusiness,
    Agent,
    Artifact,
    Boundary,
    Card,
    Circle,
    Cloud,
    Collections,
    Control,
    Database,
    Entity,
    File,
    Folder,
    Frame,
    Hexagon,
    Label,
    Node,
    Person,
    Process,
    Queue,
    Stack,
    Storage,
    UseCase,
    UseCaseBusiness,
}

impl Symbol {
    pub fn key(self) -> &'static str {
        match self {
            Self::Action => "action",
            Self::Actor => "actor",
            Self::ActorBusiness => "actor_business",
            Self::Agent => "agent",
            Self::Artifact => "artifact",
            Self::Boundary => "boundary",
            Self::Card => "card",
            Self::Circle => "circle",
            Self::Cloud => "cloud",
            Self::Collections => "collections",
            Self::Control => "control",
            Self::Database => "database",
            Self::Entity => "entity",
            Self::File => "file",
            Self::Folder => "folder",
            Self::Frame => "frame",
            Self::Hexagon => "hexagon",
            Self::Label => "label",
            Self::Node => "node",
            Self::Person => "person",
            Self::Process => "process",
            Self::Queue => "queue",
            Self::Stack => "stack",
            Self::Storage => "storage",
            Self::UseCase => "usecase",
            Self::UseCaseBusiness => "usecase_business",
        }
    }

    pub fn can_contain(self) -> bool {
        matches!(
            self,
            Self::Action
                | Self::Artifact
                | Self::Card
                | Self::Cloud
                | Self::Database
                | Self::File
                | Self::Folder
                | Self::Frame
                | Self::Hexagon
                | Self::Node
                | Self::Process
                | Self::Queue
                | Self::Stack
                | Self::Storage
        )
    }
}

/// How an element entered the inventory.
pub enum Declaration {
    Explicit {
        alias: Option<String>,
        roles: Vec<String>,
    },
    Implicit,
}

#[derive(Clone, Debug)]
pub struct Element {
    pub id: ElementId,
    pub kind: ElementKind,
    pub parent: Option<ElementId>,
    pub alias: Option<String>,
    pub name: String,
    pub roles: Vec<String>,
    pub origin: Origin,
    pub implicit: bool,
}

impl Element {
    pub fn port_owner(&self) -> Option<ElementId> {
        match self.kind {
            ElementKind::Port(_) => self.parent,
            _ => None,
        }
    }
}

pub use diagrs_core::Direction;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationKind {
    Link,
    Dependency,
    Bidirectional,
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub from: ElementId,
    pub to: ElementId,
    pub kind: RelationKind,
    pub label: Option<String>,
    pub hidden: bool,
    /// Relative placement of the target from the source.
    pub direction: Option<Direction>,
    pub origin: Origin,
}

/// Socket decorations at the two ends of an undirected structural link.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sockets {
    pub from: bool,
    pub to: bool,
}

#[derive(Default, Debug)]
pub struct Model {
    elements: Vec<Element>,
    relations: Vec<Relation>,
}

impl Model {
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    pub fn relations(&self) -> &[Relation] {
        &self.relations
    }

    pub fn element(&self, id: ElementId) -> Option<&Element> {
        self.elements.get(id.0)
    }

    /// Lists the immediate parent first, ending at the outermost container.
    pub fn ancestors(&self, id: ElementId) -> impl Iterator<Item = &Element> {
        std::iter::successors(self.element(id).and_then(|element| element.parent), |id| {
            self.element(*id).and_then(|element| element.parent)
        })
        .filter_map(|id| self.element(id))
    }

    pub fn with_role<'a>(&'a self, role: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.elements
            .iter()
            .filter(move |element| element.roles.iter().any(|candidate| candidate == role))
    }

    /// Inserts an element under an existing container. Ports require a component owner.
    pub fn add_element(
        &mut self,
        kind: ElementKind,
        parent: Option<ElementId>,
        name: String,
        declaration: Declaration,
        origin: Origin,
    ) -> Option<ElementId> {
        let valid_parent = match (kind, parent) {
            (ElementKind::Port(_), Some(id)) => self
                .element(id)
                .is_some_and(|owner| owner.kind == ElementKind::Component),
            (ElementKind::Port(_), None) => false,
            (_, Some(id)) => self
                .element(id)
                .is_some_and(|parent| parent.kind.can_contain()),
            (_, None) => true,
        };
        if !valid_parent {
            return None;
        }
        let id = ElementId(self.elements.len());
        let (alias, roles, implicit) = match declaration {
            Declaration::Explicit { alias, roles } => (alias, roles, false),
            Declaration::Implicit => (None, Vec::new(), true),
        };
        self.elements.push(Element {
            id,
            kind,
            parent,
            alias,
            name,
            roles,
            origin,
            implicit,
        });
        Some(id)
    }

    /// Replaces the display data and origin of an implicit element with its declaration.
    /// Its identity and containment stay at the location where it was introduced.
    pub fn declare_implicit(
        &mut self,
        id: ElementId,
        name: String,
        alias: Option<String>,
        roles: Vec<String>,
        origin: Origin,
    ) -> bool {
        let Some(element) = self
            .elements
            .get_mut(id.0)
            .filter(|element| element.implicit)
        else {
            return false;
        };
        element.name = name;
        element.alias = alias;
        element.roles = roles;
        element.origin = origin;
        element.implicit = false;
        true
    }

    /// Reclassifies a provisional unadorned endpoint at its explicit symbol's
    /// containment location. The endpoint keeps its ID and existing relations.
    pub fn bind_implicit_symbol(
        &mut self,
        id: ElementId,
        symbol: Symbol,
        parent: Option<ElementId>,
    ) -> bool {
        if let Some(parent) = parent {
            if id == parent
                || !self
                    .element(parent)
                    .is_some_and(|element| element.kind.can_contain())
                || self.ancestors(parent).any(|ancestor| ancestor.id == id)
            {
                return false;
            }
        }
        let Some(element) = self.elements.get_mut(id.0).filter(|element| {
            element.implicit
                && (element.kind == ElementKind::Interface
                    || element.kind == ElementKind::Symbol(symbol))
        }) else {
            return false;
        };
        element.kind = ElementKind::Symbol(symbol);
        element.parent = parent;
        true
    }

    pub fn add_relation(&mut self, relation: Relation) -> bool {
        if self.element(relation.from).is_none() || self.element(relation.to).is_none() {
            return false;
        }
        self.relations.push(relation);
        true
    }
}

pub use diagrs_core::{ElementStyle, StyleProperty, Styled};

/// A sprite in a label's plain text fallback, located by UTF-8 byte range.
#[derive(Clone, Debug)]
pub struct InlineSprite {
    pub name: String,
    pub range: std::ops::Range<usize>,
}

/// A visible line in a structural label, separate from the element name.
#[derive(Clone, Debug)]
pub enum LabelBand {
    Text {
        text: String,
        size: Option<f64>,
        bold: bool,
        italic: bool,
        sprites: Vec<InlineSprite>,
    },
    Sprite(String),
}

#[cfg(feature = "presentation")]
impl LabelBand {
    fn label(&self) -> &str {
        match self {
            Self::Text { text, .. } => text,
            Self::Sprite(name) => name,
        }
    }
}

pub use diagrs_core::rich_text::TextAlign as LabelAlignment;

/// Presentation of a component occurrence, independent of its model kind.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ComponentStyle {
    Uml1,
    #[default]
    Uml2,
    Rectangle,
}

pub use diagrs_core::PackagePlacement;

#[derive(Default, Debug)]
pub struct Presentation {
    pub package_placement: std::collections::HashMap<ElementId, PackagePlacement<ElementId>>,
    pub package_layout_diagnostics: Vec<diagrs_core::Diagnostic>,
    pub rich_elements: std::collections::HashMap<ElementId, diagrs_core::rich_text::RichDocument>,
    pub rich_relations: std::collections::HashMap<RelationId, diagrs_core::rich_text::RichDocument>,
    pub styles: Vec<StyleProperty>,
    pub elements: std::collections::HashMap<ElementId, ElementStyle>,
    pub component_styles: std::collections::HashMap<ElementId, Styled<ComponentStyle>>,
    pub document: diagrs_core::DocumentPresentation<ElementId>,
    pub element_labels: std::collections::HashMap<ElementId, String>,
    pub label_bands: std::collections::HashMap<ElementId, Vec<LabelBand>>,
    pub relation_style: ElementStyle,
    pub relation_styles: std::collections::HashMap<RelationId, ElementStyle>,
    pub bold_relations: std::collections::HashSet<RelationId>,
    pub sockets: std::collections::HashMap<RelationId, Sockets>,
    pub label_alignments: std::collections::HashMap<ElementId, LabelAlignment>,
    pub show_stereotypes: Option<bool>,
    pub visible_roles: std::collections::HashMap<ElementId, Vec<String>>,
    pub relation_labels: std::collections::HashMap<RelationId, String>,
    pub hidden: std::collections::HashSet<ElementId>,
    pub sideways: Option<Styled<bool>>,
    pub default_direction: Option<Direction>,
    pub conventional_layout: Option<diagrs_core::ConventionalLayout>,
    pub relation_tracks: std::collections::HashMap<RelationId, diagrs_core::LinkTrack>,
}

/// A stable model-local index into the append-only relation inventory.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RelationId(pub usize);

impl Model {
    pub fn relation(&self, id: RelationId) -> Option<&Relation> {
        self.relations.get(id.0)
    }
}

#[cfg(feature = "presentation")]
pub mod presentation;
