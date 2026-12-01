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
        let mut blocks = frontend.analyze(source)?;
        for block in &mut blocks {
            let Some(key) = block.family_key() else {
                continue;
            };
            let registered = self.families.get(key).copied();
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
        Ok(blocks)
    }
}
