//! Source and typed analysis contracts shared by notation frontends and families.

mod analysis;
mod diagnostic;
mod family;
mod source;

pub use analysis::{Block, Frontend};
pub use diagnostic::Diagnostic;
pub use family::Family;
pub use source::{SourceFile, SourceSpan};
