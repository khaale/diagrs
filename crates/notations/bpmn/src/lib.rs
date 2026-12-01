//! Analysis of the process and authored diagram planes in BPMN 2.0 XML.

pub mod ast;
mod di;
mod lower;

use ast::Ast;
use diagrs_core::{inspection::SyntaxProjector, Block, Diagnostic, Frontend, SourceFile};

pub const NOTATION: &str = "bpmn";

#[derive(Clone, Copy, Debug, Default)]
pub struct Bpmn;

impl Frontend for Bpmn {
    fn syntax_projector(&self) -> Option<SyntaxProjector> {
        Some(ast::projector())
    }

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
