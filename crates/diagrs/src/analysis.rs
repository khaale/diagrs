use diagrs_core::{Block, Diagnostic, DiagnosticKind, SourceFile};

use crate::Application;

impl Application {
    pub fn analyze(&self, notation: &str, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let frontend = self.frontends.get(notation).ok_or_else(|| {
            Diagnostic::at(
                format!("No frontend registered for {notation}"),
                source.full_span(),
            )
        })?;
        let mut blocks = frontend.frontend.analyze(source)?;
        self.verify_families(&mut blocks);
        Ok(blocks)
    }

    /// Analyzes every recoverable block and returns document-level diagnostics separately.
    pub fn analyze_recovering(
        &self,
        notation: &str,
        source: &SourceFile,
    ) -> Result<(Vec<Block>, Vec<Diagnostic>), Diagnostic> {
        self.inspect_blocks(notation, source, false)
    }

    pub(crate) fn inspect_blocks(
        &self,
        notation: &str,
        source: &SourceFile,
        retain_syntax: bool,
    ) -> Result<(Vec<Block>, Vec<Diagnostic>), Diagnostic> {
        let frontend = self.frontends.get(notation).ok_or_else(|| {
            Diagnostic::at(
                format!("No frontend registered for {notation}"),
                source.full_span(),
            )
        })?;
        let (mut blocks, diagnostics) = frontend.frontend.inspect(source, retain_syntax);
        self.verify_families(&mut blocks);
        Ok((blocks, diagnostics))
    }

    pub(crate) fn verify_families(&self, blocks: &mut [Block]) {
        for block in blocks {
            let Some(key) = block.family_key() else {
                continue;
            };
            let registered = self.families.get(key).map(|family| family.kind);
            if registered.is_none()
                || block
                    .family_type()
                    .is_some_and(|kind| Some(kind) != registered)
            {
                block.reject_model(Diagnostic::located(
                    DiagnosticKind::MissingFamily,
                    format!("No compatible family registered for {key}"),
                    block.source().clone(),
                ));
            }
        }
    }
}
