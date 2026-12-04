//! Source and typed analysis contracts shared by notation frontends and families.

mod analysis;
mod diagnostic;
mod family;
pub mod inspection;
mod presentation;
pub mod rich_text;
mod source;

pub use analysis::{Block, Completeness, EngineRequest, Frontend};
pub use diagnostic::{Diagnostic, DiagnosticKind};
pub use family::Family;
pub use presentation::PackagePlacement;
pub use presentation::{
    Annotation, AnnotationKind, CanvasDecoration, ConnectorTrack, ConventionalLayout, DashPattern,
    Direction, DocumentPresentation, ElementStyle, GradientDirection, GradientStop, Hyperlink,
    InlineLink, Insets, LinkTrack, NoteShape, PackageShape, Sprite, SpritePixels, StrokeColor,
    StructuralRouting, StyleProperty, Styled, TextReference, TextReferenceKind, UmlNodeKey,
    UmlPresentation, VisualGroup,
};
pub use source::{ExpandedText, ExpansionSpan, Invocation, Origin, SourceFile, SourceSpan};
