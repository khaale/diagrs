use diagrs_core::{Block, Diagnostic, SourceFile};

use crate::Application;

impl Application {
    pub fn analyze(&self, notation: &str, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let frontend = self.frontends.get(notation).ok_or_else(|| {
            Diagnostic::at(
                format!("No frontend registered for {notation}"),
                source.full_span(),
            )
        })?;
        let blocks = frontend.analyze(source)?;
        for block in &blocks {
            if self.families.get(block.family_key()) != Some(&block.family_type()) {
                return Err(Diagnostic::at(
                    format!("No compatible family registered for {}", block.family_key()),
                    block.source().clone(),
                ));
            }
        }
        Ok(blocks)
    }
}
