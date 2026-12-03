pub mod activity;
pub mod state;
pub mod timing;

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Origin};

use crate::ast::{Ast, DiagramKind, Node, NodeKind};

#[derive(Default)]
pub(crate) struct Evidence {
    activity: bool,
    state: bool,
    timing: bool,
    in_sequence_reference: bool,
}

impl Evidence {
    pub(crate) fn sequence_reference(&mut self, line: &str) -> bool {
        // A multiline sequence reference can contain arbitrary text.
        if self.in_sequence_reference {
            if line.eq_ignore_ascii_case("end ref") {
                self.in_sequence_reference = false;
            }
            return true;
        }
        let mut words = line.split_whitespace();
        if words
            .next()
            .is_some_and(|word| word.eq_ignore_ascii_case("ref"))
            && words
                .next()
                .is_some_and(|word| word.eq_ignore_ascii_case("over"))
        {
            self.in_sequence_reference = !line.contains(':');
            return true;
        }
        false
    }

    pub(crate) fn observe(&mut self, line: &str, activity_candidate: bool) {
        self.activity |= activity_candidate && activity::recognizes(line);
        self.state |= state::recognizes(line);
        self.timing |= timing::recognizes(line);
    }

    pub(crate) fn diagram_kind(&self) -> Option<DiagramKind> {
        match (self.activity, self.state, self.timing) {
            (true, false, false) => Some(DiagramKind::Activity),
            (false, true, false) => Some(DiagramKind::State),
            (false, false, true) => Some(DiagramKind::Timing),
            _ => None,
        }
    }
}

pub(crate) fn parse(family: DiagramKind, line: &str) -> Option<NodeKind> {
    match family {
        DiagramKind::Activity => activity::parse(line).map(NodeKind::Activity),
        DiagramKind::State => state::parse(line).map(NodeKind::State),
        DiagramKind::Timing => timing::parse(line).map(NodeKind::Timing),
        _ => None,
    }
}

pub(crate) fn lower(ast: &Ast<'_>) -> Block {
    let mut diagnostics = ast.expanded.diagnostics.clone();
    for Node { span, kind, .. } in &ast.nodes {
        match kind {
            NodeKind::Recovery { diagnostic } => diagnostics.push(diagnostic.clone()),
            NodeKind::Shared(crate::ast::shared::Command::Visibility { .. })
                if ast.diagram_kind() == DiagramKind::State => {}
            NodeKind::Shared(crate::ast::shared::Command::Visibility {
                selector,
                entity_only: false,
                ..
            }) if matches!(crate::visibility::Selector::parse(selector, false),
                    crate::visibility::Selector::Portion { target, .. }
                    if target.is_empty() || crate::visibility::role(target).is_some()
                        || crate::visibility::portion_name(target).is_some()) => {}
            NodeKind::Shared(crate::ast::shared::Command::Orientation { .. })
                if ast.diagram_kind() == DiagramKind::Timing =>
            {
                diagnostics.push(located(
                    ast.expanded.origin(span).unwrap(),
                    DiagnosticKind::Unsupported,
                    "Unsupported Timing orientation",
                ))
            }
            kind if ast.diagram_kind() != DiagramKind::Activity
                && crate::uml_presentation::handles(kind) => {}
            NodeKind::Shared(crate::ast::shared::Command::Sprite { .. })
                if ast.diagram_kind() == DiagramKind::Activity => {}
            NodeKind::Shared(
                crate::ast::shared::Command::Annotation { .. }
                | crate::ast::shared::Command::TextLine(_)
                | crate::ast::shared::Command::EndText,
            ) => {}
            NodeKind::Shared(
                crate::ast::shared::Command::SkinParam { .. }
                | crate::ast::shared::Command::SkinStart(_)
                | crate::ast::shared::Command::SkinEnd,
            ) => {}
            NodeKind::Shared(_) | NodeKind::LayoutRequest(_) => diagnostics.push(located(
                ast.expanded.origin(span).unwrap(),
                DiagnosticKind::Unsupported,
                "This shared directive has no behavioral analysis support",
            )),
            _ => {}
        }
    }
    let block = match ast.diagram_kind() {
        DiagramKind::Activity => activity::lower(ast, &mut diagnostics),
        DiagramKind::State => state::lower(ast, &mut diagnostics),
        DiagramKind::Timing => timing::lower(ast, &mut diagnostics),
        _ => unreachable!("behavioral family dispatch"),
    };
    block.with_diagnostics(diagnostics)
}

fn located(origin: &Origin, kind: DiagnosticKind, message: impl Into<String>) -> Diagnostic {
    Diagnostic::located(kind, message, origin.location().clone())
}

fn keyword<'a>(line: &'a str, word: &str) -> Option<&'a str> {
    line.strip_prefix(word)
        .filter(|rest| rest.starts_with(char::is_whitespace))
        .map(str::trim_start)
}

fn declaration<'a>(line: &'a str, word: &str) -> Option<&'a str> {
    let rest = keyword(line, word)?;
    if keyword(rest, "is").is_some_and(|value| value != "{") {
        return None;
    }
    let first = rest.split_whitespace().next()?;
    (first.starts_with('"') || identifier(first.trim_end_matches(['{', ':'])).is_some())
        .then_some(rest)
}

fn identifier(text: &str) -> Option<&str> {
    (!text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_')).then_some(text)
}

fn quoted(text: &str) -> Option<(&str, &str)> {
    let text = text.strip_prefix('"')?;
    let end = text.find('"')?;
    (end > 0).then(|| (&text[..end], text[end + 1..].trim_start()))
}

fn nonempty(text: &str) -> Option<&str> {
    let text = text.trim();
    (!text.is_empty()).then_some(text)
}
