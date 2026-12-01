use crate::{ExpansionSpan, Origin, SourceSpan};

/// A source-linked style declaration in cascade order.
#[derive(Clone, Debug)]
pub struct StyleProperty {
    pub selectors: Vec<String>,
    pub name: String,
    pub value: String,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Styled<T> {
    pub value: T,
    pub origin: Origin,
}

/// Effective source-authored properties, with one winning declaration per property.
#[derive(Clone, Debug, Default)]
pub struct ElementStyle {
    pub fill: Option<Styled<[u8; 3]>>,
    pub stroke: Option<Styled<[u8; 3]>>,
    pub text: Option<Styled<[u8; 3]>>,
    pub font_size: Option<Styled<f64>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnnotationKind {
    Title,
    Caption,
    Header,
    Footer,
    Legend,
    Note,
}

/// Authored text and its resolved family-local targets.
#[derive(Clone, Debug)]
pub struct Annotation<Id> {
    pub kind: AnnotationKind,
    pub placement: String,
    pub targets: Vec<Id>,
    pub text: String,
    /// Visible text prepared by the notation frontend.
    pub display: String,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct VisualGroup<Id> {
    pub label: String,
    pub members: Vec<Id>,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Sprite {
    pub name: String,
    pub format: String,
    pub data: String,
    pub origin: Origin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TextReferenceKind {
    Link {
        target: String,
        label: Option<String>,
    },
    Sprite {
        name: String,
    },
    Markup,
}

#[derive(Clone, Debug)]
pub struct TextReference {
    pub kind: TextReferenceKind,
    pub authored: String,
    pub expanded: ExpansionSpan,
    /// Exact authored bytes when the reference is in an unchanged command.
    pub source: Option<SourceSpan>,
    pub owner: Option<String>,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct DocumentPresentation<Id> {
    pub canvas: Option<Styled<[u8; 3]>>,
    pub annotations: Vec<Annotation<Id>>,
    pub groups: Vec<VisualGroup<Id>>,
    pub sprites: Vec<Sprite>,
    pub references: Vec<TextReference>,
}

impl<Id> Default for DocumentPresentation<Id> {
    fn default() -> Self {
        Self {
            canvas: None,
            annotations: Vec::new(),
            groups: Vec::new(),
            sprites: Vec::new(),
            references: Vec::new(),
        }
    }
}
