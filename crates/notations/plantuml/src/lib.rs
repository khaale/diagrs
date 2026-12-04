//! PlantUML analysis with inspectable authored and expanded syntax.

pub mod ast;
mod behavioral;
mod creole;
mod data;
mod document;
mod icons;
mod images;
mod input;
mod inspection;
mod layout_directives;
mod lower;
mod preprocess;
mod sequence_lower;
mod shared;
mod sprites;
mod stdlib;
pub mod structural_uml;
mod styles;
mod tim_expression;
mod uml_presentation;
mod visibility;

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Frontend, SourceFile};

pub use document::{AuthoredBlock, Dialect, Document};
pub use input::{
    ExpansionLimits, IncludeResolver, InputOptions, InputPermissions, LocalIncludeSelection,
    ResourceError, ResourceRequest, ResourceTarget, UrlResourceError,
};
pub use preprocess::{ExpandedBlock, OriginEntry};
pub use stdlib::BundledLibraries;

pub const NOTATION: &str = "plantuml";

/// Resolves link-label wrapping for explicit built-in Component ELK placement.
pub fn component_elk_label_width(block: &Block) -> f64 {
    block
        .presentation::<diagrs_structural::Presentation>()
        .map_or(f64::INFINITY, |data| {
            styles::component_elk_label_width(&data.styles)
        })
}

pub struct PlantUml {
    resolver: Box<dyn IncludeResolver>,
    options: InputOptions,
    local_include_selection: LocalIncludeSelection,
}

impl PlantUml {
    pub fn new(resolver: impl IncludeResolver + 'static) -> Self {
        Self::with_options(resolver, InputOptions::default())
    }

    pub fn with_options(resolver: impl IncludeResolver + 'static, options: InputOptions) -> Self {
        Self {
            resolver: Box::new(resolver),
            options,
            local_include_selection: LocalIncludeSelection::Documented,
        }
    }

    /// Select how this frontend handles ordinary local include block suffixes.
    pub fn with_local_include_selection(mut self, selection: LocalIncludeSelection) -> Self {
        self.local_include_selection = selection;
        self
    }
}

impl Default for PlantUml {
    fn default() -> Self {
        Self::new(BundledLibraries)
    }
}

impl Frontend for PlantUml {
    fn syntax_projector(&self) -> Option<diagrs_core::inspection::SyntaxProjector> {
        use diagrs_core::inspection::{PayloadSchema, Projection, SyntaxProjector};
        Some(SyntaxProjector::new(Projection::new(
            PayloadSchema::built_in("urn:diagrs:plantuml-ast:1", "urn:diagrs:plantuml-ast:2")
                .expect("built-in schema URI"),
            inspection::project,
        )))
    }

    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let document = Document::scan(source);
        if let Some(diagnostic) = document.diagnostics.first() {
            return Err(diagnostic.clone());
        }
        if document.blocks.is_empty() {
            return Err(Diagnostic::located(
                DiagnosticKind::Unrecognized,
                "No supported PlantUML block found",
                source.full_span(),
            ));
        }
        Ok(document
            .analyze_blocks(
                &*self.resolver,
                self.options,
                self.local_include_selection,
                |expanded, budget| {
                    images::resolve(
                        expanded.parse().lower(),
                        &*self.resolver,
                        self.options.permissions,
                        budget,
                    )
                },
            )
            .collect())
    }

    fn inspect(&self, source: &SourceFile, retain_syntax: bool) -> (Vec<Block>, Vec<Diagnostic>) {
        let document = Document::scan(source);
        let blocks: Vec<_> = document
            .analyze_blocks(
                &*self.resolver,
                self.options,
                self.local_include_selection,
                |expanded, budget| {
                    let ast = expanded.parse();
                    let block = images::resolve(
                        ast.lower(),
                        &*self.resolver,
                        self.options.permissions,
                        budget,
                    );
                    if retain_syntax {
                        let nodes = ast.nodes;
                        block.with_syntax(ast::OwnedSyntax {
                            diagram_kind: ast.family,
                            expanded,
                            nodes,
                        })
                    } else {
                        block
                    }
                },
            )
            .collect();
        let mut diagnostics = document.diagnostics;
        if blocks.is_empty() && diagnostics.is_empty() {
            diagnostics.push(Diagnostic::located(
                DiagnosticKind::Unrecognized,
                "No supported PlantUML block found",
                source.full_span(),
            ));
        }
        (blocks, diagnostics)
    }
}
