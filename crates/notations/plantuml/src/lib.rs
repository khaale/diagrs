//! PlantUML component and sequence analysis with inspectable authored and expanded syntax.

pub mod ast;
mod document;
mod lower;
mod preprocess;
mod sequence_lower;
mod styles;

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Frontend, SourceFile};

pub use document::{AuthoredBlock, Document};
pub use preprocess::{ExpandedBlock, IncludeResolver, OriginEntry};

pub const NOTATION: &str = "plantuml";

pub struct PlantUml {
    resolver: Box<dyn IncludeResolver>,
}

impl PlantUml {
    pub fn new(resolver: impl IncludeResolver + 'static) -> Self {
        Self {
            resolver: Box::new(resolver),
        }
    }
}

impl Default for PlantUml {
    fn default() -> Self {
        Self::new(|_: &std::path::Path, _: &std::path::Path| None)
    }
}

impl Frontend for PlantUml {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let document = Document::scan(source);
        if let Some(diagnostic) = document.diagnostics.first() {
            return Err(diagnostic.clone());
        }
        if document.blocks.is_empty() {
            return Err(Diagnostic::located(
                DiagnosticKind::Unrecognized,
                "No @startuml block found",
                source.full_span(),
            ));
        }
        Ok((0..document.blocks.len())
            .map(|index| document.expand(index, &*self.resolver).unwrap().analyze())
            .collect())
    }
}
