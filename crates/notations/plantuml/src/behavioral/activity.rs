use std::collections::HashMap;

use diagrs_behavioral::activity::{
    Activity, Flow, Model, Node, NodeId, NodeKind as Fact, Presentation,
};
use diagrs_core::{Block, Diagnostic, DiagnosticKind, Origin};

use super::{keyword, located, nonempty, quoted};
use crate::ast::{Ast, NodeKind};

#[derive(Debug, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    Start,
    End,
    Action {
        label: String,
    },
    If {
        condition: String,
        label: Option<String>,
        legacy: bool,
    },
    Else {
        label: Option<String>,
    },
    EndIf,
    LegacyFlow {
        starts: bool,
        label: Option<String>,
        target: LegacyTarget,
    },
}

#[derive(Debug, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LegacyTarget {
    Action { label: String },
    End,
}

pub(super) fn recognizes(line: &str) -> bool {
    matches!(line, "start" | "stop")
        || line.starts_with(':')
        || keyword(line, "if").is_some_and(|rest| rest.starts_with(['(', '"']))
        || line
            .strip_prefix("(*)")
            .is_some_and(|rest| rest.trim_start().starts_with("-->"))
}

pub(super) fn parse(line: &str) -> Option<Command> {
    match line {
        "start" => return Some(Command::Start),
        "stop" | "end" => return Some(Command::End),
        "endif" => return Some(Command::EndIf),
        "else" => return Some(Command::Else { label: None }),
        _ => {}
    }
    if let Some(action) = line.strip_prefix(':') {
        return Some(Command::Action {
            label: nonempty(action.strip_suffix(';')?)?.to_owned(),
        });
    }
    if let Some(rest) = keyword(line, "if") {
        let legacy = rest.starts_with('"');
        let (condition, tail) = if legacy {
            quoted(rest)?
        } else {
            parenthesized(rest)?
        };
        let label = if tail == "then" {
            None
        } else {
            let (label, "") = parenthesized(keyword(tail, "then")?)? else {
                return None;
            };
            Some(label.to_owned())
        };
        return Some(Command::If {
            condition: condition.to_owned(),
            label,
            legacy,
        });
    }
    if let Some(rest) = keyword(line, "else") {
        let (label, "") = parenthesized(rest)? else {
            return None;
        };
        return Some(Command::Else {
            label: Some(label.to_owned()),
        });
    }
    let starts = line.starts_with("(*)");
    let tail = if starts {
        line["(*)".len()..].trim_start()
    } else {
        line
    };
    let tail = tail.strip_prefix("-->")?.trim_start();
    let (label, tail) = if let Some(rest) = tail.strip_prefix('[') {
        let (label, tail) = rest.split_once(']')?;
        (Some(nonempty(label)?.to_owned()), tail.trim_start())
    } else {
        (None, tail)
    };
    let target = if tail == "(*)" {
        LegacyTarget::End
    } else {
        let (action, "") = quoted(tail)? else {
            return None;
        };
        LegacyTarget::Action {
            label: action.to_owned(),
        }
    };
    Some(Command::LegacyFlow {
        starts,
        label,
        target,
    })
}

fn parenthesized(text: &str) -> Option<(&str, &str)> {
    let mut depth = 1;
    let rest = text.strip_prefix('(')?;
    for (offset, ch) in rest.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some((nonempty(&rest[..offset])?, rest[offset + 1..].trim_start()));
                }
            }
            _ => {}
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Syntax {
    Current,
    Legacy,
}

impl Command {
    fn syntax(&self) -> Option<Syntax> {
        match self {
            Self::LegacyFlow { .. } | Self::If { legacy: true, .. } => Some(Syntax::Legacy),
            Self::Start | Self::End | Self::Action { .. } | Self::If { legacy: false, .. } => {
                Some(Syntax::Current)
            }
            Self::Else { .. } | Self::EndIf => None,
        }
    }
}

struct Pending {
    from: NodeId,
    order: usize,
    label: Option<String>,
    label_origin: Option<Origin>,
}

struct Branch {
    other: Option<Pending>,
    first_exit: Option<Pending>,
    origin: Origin,
}

#[derive(Default)]
struct Lowerer {
    model: Model,
    flows: Vec<(usize, Flow)>,
    next_flow: usize,
    tail: Option<Pending>,
    branches: Vec<Branch>,
    legacy_actions: HashMap<String, NodeId>,
    syntax: Option<Syntax>,
}

impl Lowerer {
    fn pending(&mut self, from: NodeId, label: Option<&str>, origin: &Origin) -> Pending {
        let order = self.next_flow;
        self.next_flow += 1;
        Pending {
            from,
            order,
            label: label.map(str::to_owned),
            label_origin: label.map(|_| origin.clone()),
        }
    }

    fn connect(&mut self, pending: Pending, to: NodeId, origin: &Origin) {
        self.flows.push((
            pending.order,
            Flow {
                from: pending.from,
                to,
                label: pending.label,
                origin: origin.clone(),
                label_origin: pending.label_origin,
            },
        ));
    }

    fn node(&mut self, kind: Fact, origin: &Origin) -> NodeId {
        let id = NodeId(self.model.nodes.len());
        self.model.nodes.push(Node {
            kind,
            origin: origin.clone(),
        });
        if let Some(pending) = self.tail.take() {
            self.connect(pending, id, origin);
        }
        id
    }

    fn start(&mut self, origin: &Origin) {
        self.tail = None;
        let id = self.node(Fact::Start, origin);
        self.tail = Some(self.pending(id, None, origin));
    }

    fn action(&mut self, label: &str, origin: &Origin) {
        let id = self.node(Fact::Action(label.to_owned()), origin);
        self.tail = Some(self.pending(id, None, origin));
    }

    fn legacy_action(&mut self, label: &str, origin: &Origin) {
        let id = if let Some(&id) = self.legacy_actions.get(label) {
            if let Some(pending) = self.tail.take() {
                self.connect(pending, id, origin);
            }
            id
        } else {
            let id = self.node(Fact::Action(label.to_owned()), origin);
            self.legacy_actions.insert(label.to_owned(), id);
            id
        };
        self.tail = Some(self.pending(id, None, origin));
    }

    fn step(&mut self, command: &Command, origin: &Origin) -> Result<(), &'static str> {
        if let Some(syntax) = command.syntax() {
            if self.syntax.is_some_and(|previous| previous != syntax) {
                self.tail = None;
                return Err("Cannot mix current and legacy activity syntax");
            }
            self.syntax = Some(syntax);
        }
        match command {
            Command::Start => self.start(origin),
            Command::End => {
                self.node(Fact::End, origin);
            }
            Command::Action { label } => self.action(label, origin),
            Command::LegacyFlow {
                starts,
                label,
                target,
            } => {
                if *starts {
                    self.start(origin);
                }
                let missing_source = self.tail.is_none();
                if let (Some(tail), Some(label)) = (&mut self.tail, label) {
                    tail.label = Some(label.clone());
                    tail.label_origin = Some(origin.clone());
                }
                match target {
                    LegacyTarget::Action { label } => self.legacy_action(label, origin),
                    LegacyTarget::End => {
                        self.node(Fact::End, origin);
                    }
                }
                if missing_source {
                    return Err("Legacy arrow has no supported source");
                }
            }
            Command::If {
                condition, label, ..
            } => {
                let id = self.node(Fact::Decision(condition.clone()), origin);
                self.tail = Some(self.pending(id, label.as_deref(), origin));
                let other = self.pending(id, None, origin);
                self.branches.push(Branch {
                    other: Some(other),
                    first_exit: None,
                    origin: origin.clone(),
                });
            }
            Command::Else { label } => {
                let branch = self.branches.last_mut().ok_or("Else without if")?;
                let mut other = branch.other.take().ok_or("Repeated else")?;
                other.label = label.clone();
                other.label_origin = label.as_ref().map(|_| origin.clone());
                branch.first_exit = self.tail.replace(other);
            }
            Command::EndIf => {
                let branch = self.branches.pop().ok_or("Endif without if")?;
                let first = branch.first_exit.or(branch.other);
                if self.tail.is_some() || first.is_some() {
                    let id = self.node(Fact::Merge, origin);
                    if let Some(pending) = first {
                        self.connect(pending, id, origin);
                    }
                    self.tail = Some(self.pending(id, None, origin));
                }
            }
        }
        Ok(())
    }
}

pub(super) fn lower(ast: &Ast<'_>, diagnostics: &mut Vec<Diagnostic>) -> Block {
    let mut graph = Lowerer::default();
    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        match &node.kind {
            NodeKind::Activity(command) => {
                if let Err(message) = graph.step(command, origin) {
                    diagnostics.push(located(origin, DiagnosticKind::Syntax, message));
                }
            }
            NodeKind::Recovery { .. } => graph.tail = None,
            _ => {}
        }
    }
    for branch in graph.branches {
        diagnostics.push(located(
            &branch.origin,
            DiagnosticKind::Syntax,
            "Unclosed activity if",
        ));
    }
    graph.flows.sort_by_key(|(order, _)| *order);
    graph.model.flows = graph.flows.into_iter().map(|(_, flow)| flow).collect();
    Block::new::<Activity>(ast.expanded.source().clone(), graph.model)
        .with_presentation(presentation(ast))
}

fn presentation(ast: &Ast<'_>) -> Presentation {
    use crate::styles::{resolve, rules};

    let mut rules = rules(ast);
    for rule in &mut rules {
        if rule.name.eq_ignore_ascii_case("ArrowColor")
            && rule
                .selectors
                .last()
                .is_some_and(|path| path.eq_ignore_ascii_case("activityDiagram"))
        {
            rule.selectors.push("arrow".into());
            rule.name = "LineColor".into();
        }
    }
    let resolve = |kind| resolve(&rules, "activitydiagram", kind, &[]);
    let action = resolve("activity");
    let mut diamond = resolve("diamond");
    if diamond.text.is_none() {
        diamond.text = action.text.clone();
    }
    Presentation {
        action,
        diamond,
        arrow: resolve("arrow"),
    }
}
