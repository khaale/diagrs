use std::any::{Any, TypeId};

use crate::inspection::SyntaxProjector;
use crate::{Diagnostic, Family, Origin, SourceFile, SourceSpan};

pub trait Frontend: Send + Sync {
    /// Optional projection for the syntax this frontend retains during inspection.
    fn syntax_projector(&self) -> Option<SyntaxProjector> {
        None
    }

    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic>;

    /// Inspection can retain syntax and return document diagnostics alongside recovered blocks.
    fn inspect(&self, source: &SourceFile, _retain_syntax: bool) -> (Vec<Block>, Vec<Diagnostic>) {
        match self.analyze(source) {
            Ok(blocks) => (blocks, Vec::new()),
            Err(diagnostic) => (Vec::new(), vec![diagnostic]),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Completeness {
    Complete,
    Partial,
}

/// A located engine selection authored in the diagram.
#[derive(Clone, Debug)]
pub struct EngineRequest {
    pub name: String,
    pub origin: Origin,
}

/// A source block with a model and presentation data that can be queried by type.
pub struct Block {
    notation: Option<&'static str>,
    family_key: Option<&'static str>,
    family_type: Option<TypeId>,
    source: SourceSpan,
    model: Option<Box<dyn Any + Send + Sync>>,
    presentation: Option<Box<dyn Any + Send + Sync>>,
    syntax: Option<Box<dyn Any + Send + Sync>>,
    diagnostics: Vec<Diagnostic>,
    engine_request: Option<EngineRequest>,
    source_engine_override: Option<EngineRequest>,
}

impl Block {
    pub fn new<F: Family>(source: SourceSpan, model: F::Model) -> Self {
        Self {
            notation: None,
            family_key: Some(F::KEY),
            family_type: Some(TypeId::of::<F>()),
            source,
            model: Some(Box::new(model)),
            presentation: None,
            syntax: None,
            diagnostics: Vec::new(),
            engine_request: None,
            source_engine_override: None,
        }
    }

    /// Reports a block without an analyzed model. Its family may be known.
    pub fn unavailable(
        family_key: Option<&'static str>,
        source: SourceSpan,
        diagnostic: Diagnostic,
    ) -> Self {
        Self {
            notation: None,
            family_key,
            family_type: None,
            source,
            model: None,
            presentation: None,
            syntax: None,
            diagnostics: vec![diagnostic],
            engine_request: None,
            source_engine_override: None,
        }
    }

    pub fn family_key(&self) -> Option<&'static str> {
        self.family_key
    }

    /// The notation whose frontend produced this block, when supplied.
    pub fn notation(&self) -> Option<&'static str> {
        self.notation
    }

    pub fn with_notation(mut self, notation: &'static str) -> Self {
        self.notation = Some(notation);
        self
    }

    pub fn family_type(&self) -> Option<TypeId> {
        self.family_type
    }

    /// True if family verification left an interpretable typed model.
    pub fn has_model(&self) -> bool {
        self.model.is_some()
    }

    pub fn source(&self) -> &SourceSpan {
        &self.source
    }

    pub fn model<F: Family>(&self) -> Option<&F::Model> {
        if self.family_type == Some(TypeId::of::<F>()) {
            self.model.as_ref()?.downcast_ref()
        } else {
            None
        }
    }

    pub fn with_syntax(mut self, data: impl Any + Send + Sync) -> Self {
        self.syntax = Some(Box::new(data));
        self
    }

    pub fn syntax<S: Any>(&self) -> Option<&S> {
        self.syntax.as_ref()?.downcast_ref()
    }

    pub fn with_presentation(mut self, data: impl Any + Send + Sync) -> Self {
        self.presentation = Some(Box::new(data));
        self
    }

    pub fn presentation<P: Any>(&self) -> Option<&P> {
        self.presentation.as_ref()?.downcast_ref()
    }

    pub fn presentation_mut<P: Any>(&mut self) -> Option<&mut P> {
        self.presentation.as_mut()?.downcast_mut()
    }

    pub fn with_diagnostics(mut self, diagnostics: impl IntoIterator<Item = Diagnostic>) -> Self {
        self.diagnostics.extend(diagnostics);
        self
    }

    pub fn with_engine_request(mut self, request: Option<EngineRequest>) -> Self {
        self.engine_request = request;
        self
    }

    pub fn engine_request(&self) -> Option<&EngineRequest> {
        self.engine_request.as_ref()
    }

    /// A diagrs-specific source selector, independent of the notation request.
    pub fn with_source_engine_override(mut self, request: Option<EngineRequest>) -> Self {
        self.source_engine_override = request;
        self
    }

    pub fn source_engine_override(&self) -> Option<&EngineRequest> {
        self.source_engine_override.as_ref()
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn completeness(&self) -> Completeness {
        if self.diagnostics.is_empty() {
            Completeness::Complete
        } else {
            Completeness::Partial
        }
    }

    /// Rejects the recovered result if any syntax or meaning was lost.
    pub fn validate_strict(&self) -> Result<(), &[Diagnostic]> {
        if self.completeness() == Completeness::Complete {
            Ok(())
        } else {
            Err(self.diagnostics())
        }
    }

    /// Keep the block identity and diagnostics when its family is not registered.
    pub fn reject_model(&mut self, diagnostic: Diagnostic) {
        self.model = None;
        self.diagnostics.push(diagnostic);
    }
}
