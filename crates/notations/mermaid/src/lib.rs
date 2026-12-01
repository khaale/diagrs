//! Analysis of standalone Mermaid sequence diagrams.

pub mod ast;
mod lower;

use ast::Ast;
use diagrs_core::{Block, Diagnostic, Frontend, SourceFile};

pub const NOTATION: &str = "mermaid";

#[derive(Clone, Copy, Debug, Default)]
pub struct Mermaid;

impl Frontend for Mermaid {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        Ok(vec![Ast::parse(source)?.analyze()])
    }

    fn inspect(&self, source: &SourceFile, retain_syntax: bool) -> (Vec<Block>, Vec<Diagnostic>) {
        match Ast::parse(source) {
            Ok(ast) => {
                let block = ast.analyze();
                let block = if retain_syntax {
                    block.with_syntax(ast)
                } else {
                    block
                };
                (vec![block], Vec::new())
            }
            Err(diagnostic) => (Vec::new(), vec![diagnostic]),
        }
    }
}
