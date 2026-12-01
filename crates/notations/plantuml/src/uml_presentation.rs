use diagrs_core::{
    rich_text::RichDocument, Block, EngineRequest, ExpansionSpan, StyleProperty, UmlPresentation,
};

use crate::{
    ast::{shared::Command, Ast, NodeKind},
    creole, styles,
};

pub(super) struct Source<'a, 'text> {
    ast: &'a Ast<'text>,
    diagram: &'static str,
    rules: Vec<StyleProperty>,
    data: UmlPresentation,
    engine: Option<EngineRequest>,
}

impl<'a, 'text> Source<'a, 'text> {
    pub fn new(ast: &'a Ast<'text>, diagram: &'static str) -> Self {
        let rules = styles::rules(ast);
        let mut data = UmlPresentation::default();
        data.canvas = styles::resolve(&rules, diagram, "canvas", &[]).fill;
        let mut engine = None;
        for node in ast.nodes() {
            match &node.kind {
                NodeKind::Shared(Command::Orientation { sideways }) => {
                    data.sideways = Some(*sideways);
                }
                NodeKind::LayoutRequest(name) => {
                    engine = Some(EngineRequest {
                        name: name.clone(),
                        origin: ast.expanded.origin(&node.span).unwrap().clone(),
                    });
                }
                _ => {}
            }
        }
        Self {
            ast,
            diagram,
            rules,
            data,
            engine,
        }
    }

    pub fn label(&mut self, span: &ExpansionSpan, raw: &str, key: &str, from_end: bool) {
        let rich = creole::label(self.ast.expanded, span, raw, from_end, false);
        self.store_label(span, raw, key, rich);
    }

    pub fn relation_label(&mut self, span: &ExpansionSpan, raw: &str) {
        let rich = creole::relation_label(self.ast.expanded, span, raw);
        self.store_label(span, raw, raw, rich);
    }

    fn store_label(&mut self, span: &ExpansionSpan, raw: &str, key: &str, rich: RichDocument) {
        if creole::styled(&rich, raw) {
            self.data.insert(
                self.ast.expanded.origin(span).unwrap().clone(),
                key.to_owned(),
                rich,
            );
        }
    }

    pub fn style(&mut self, span: &ExpansionSpan, role: &str) {
        if self.rules.is_empty() {
            return;
        }
        let style = styles::resolve(&self.rules, self.diagram, role, &[]);
        self.data
            .styles
            .insert(self.ast.expanded.origin(span).unwrap().clone(), style);
    }

    pub fn attach(self, block: Block) -> Block {
        block
            .with_presentation(self.data)
            .with_engine_request(self.engine)
    }
}

pub(super) fn handles(kind: &NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::LayoutRequest(_)
            | NodeKind::StyleStart
            | NodeKind::StyleEnd
            | NodeKind::StyleSelectorStart(_)
            | NodeKind::StyleSelectorEnd
            | NodeKind::StyleProperty { .. }
            | NodeKind::Shared(
                Command::SkinParam { .. }
                    | Command::SkinStart(_)
                    | Command::SkinEnd
                    | Command::Orientation { .. }
            )
    )
}
