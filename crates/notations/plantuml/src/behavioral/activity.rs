use std::collections::HashMap;

use diagrs_behavioral::activity::{
    Activity, Flow, Model, Node, NodeId, NodeKind as Fact, Presentation,
};
use diagrs_core::{rich_text::RichDocument, Block, Diagnostic, DiagnosticKind, Origin};

use super::{keyword, located, nonempty, quoted};
use crate::ast::{Ast, NodeKind};
use crate::creole::LabelSource;
use crate::{ExpandedBlock, OriginEntry};

#[derive(Debug, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    Start,
    End {
        #[serde(skip)]
        stop: bool,
    },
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
    Arrow {
        token: String,
        label: Option<String>,
    },
    LegacyFlow {
        #[serde(skip_serializing_if = "Option::is_none")]
        arrow: Option<String>,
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
            .is_some_and(|rest| rest.trim_start().starts_with(['-', '.']))
}

pub(super) fn parse(line: &str) -> Option<Command> {
    match line {
        "start" => return Some(Command::Start),
        "stop" | "end" => {
            return Some(Command::End {
                stop: line == "stop",
            })
        }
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
    {
        let ended = line.strip_suffix(';');
        let (token, label) = crate::styles::connector::token(ended.unwrap_or(line));
        if token.starts_with('-') && token.ends_with('>') && (ended.is_some() || label.is_empty()) {
            let (shaft, _) = crate::styles::connector::ConnectorStyle::from_activity_token(token)?;
            if shaft == "->" || shaft == "-->" {
                return Some(Command::Arrow {
                    token: token.to_owned(),
                    label: nonempty(label).map(str::to_owned),
                });
            }
        }
    }
    let starts = line.starts_with("(*)");
    let tail = if starts {
        line["(*)".len()..].trim_start()
    } else {
        line
    };
    let (arrow, tail) = crate::styles::connector::token(tail);
    let (shaft, _) = crate::styles::connector::ConnectorStyle::from_token(arrow, None)?;
    if !matches!(shaft.as_str(), "->" | "-->" | ".>" | "..>") {
        return None;
    }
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
        arrow: (arrow != "-->").then(|| arrow.to_owned()),
        starts,
        label,
        target,
    })
}

pub(crate) fn multiline_action<'a>(
    expanded: &'a ExpandedBlock,
    first: &'a OriginEntry,
    entries: impl Iterator<Item = &'a OriginEntry>,
) -> Command {
    Command::Action {
        label: action_source(expanded, first, entries).text,
    }
}

fn action_source<'a>(
    expanded: &'a ExpandedBlock,
    first: &'a OriginEntry,
    entries: impl Iterator<Item = &'a OriginEntry>,
) -> LabelSource<'a> {
    let mut source = LabelSource::new(expanded);
    let opening = expanded.text().slice(&first.expanded).unwrap();
    source.append(opening.strip_prefix(':').unwrap(), &first.expanded, true);
    let mut entries = entries.peekable();
    while let Some(entry) = entries.next() {
        let line = expanded.text().slice(&entry.expanded).unwrap();
        let text = if entries.peek().is_none() {
            line.strip_suffix(';').unwrap()
        } else {
            line
        };
        source.append_payload_fragment(text, &entry.expanded, false, true);
    }
    source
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
            Self::Start
            | Self::End { .. }
            | Self::Action { .. }
            | Self::Arrow { .. }
            | Self::If { legacy: false, .. } => Some(Syntax::Current),
            Self::Else { .. } | Self::EndIf => None,
        }
    }
}

struct Pending {
    from: NodeId,
    order: usize,
    label: Option<String>,
    label_origin: Option<Origin>,
    rich: Option<RichDocument>,
    style: Option<(crate::styles::connector::ConnectorStyle, Origin)>,
}

struct Branch {
    decision: NodeId,
    other: Option<Pending>,
    first_exit: Option<Pending>,
    origin: Origin,
}

#[derive(Default)]
struct Lowerer {
    model: Model,
    flows: Vec<(
        usize,
        Flow,
        Option<RichDocument>,
        Option<diagrs_core::ElementStyle>,
    )>,
    presentation: Presentation,
    next_flow: usize,
    tail: Option<Pending>,
    last_node: Option<NodeId>,
    note_target: Option<NodeId>,
    branches: Vec<Branch>,
    legacy_actions: HashMap<String, NodeId>,
    syntax: Option<Syntax>,
    legacy_arrow_stroke: diagrs_core::ElementStyle,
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
            rich: None,
            style: None,
        }
    }

    fn connect(&mut self, pending: Pending, to: NodeId, origin: &Origin) {
        let style = pending.style.as_ref().map(|(connector, origin)| {
            let mut style = self.presentation.arrow.clone();
            if self.syntax == Some(Syntax::Legacy) {
                connector.apply_structural(&mut style, &self.legacy_arrow_stroke, origin);
            } else {
                connector.apply(&mut style, origin);
            }
            style
        });
        self.flows.push((
            pending.order,
            Flow {
                from: pending.from,
                to,
                label: pending.label,
                origin: pending
                    .style
                    .map_or_else(|| origin.clone(), |(_, origin)| origin),
                label_origin: pending.label_origin,
            },
            pending.rich,
            style,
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
        self.last_node = Some(id);
        id
    }

    fn start(&mut self, origin: &Origin) {
        self.tail = None;
        let id = self.node(Fact::Start, origin);
        self.tail = Some(self.pending(id, None, origin));
    }

    fn action(&mut self, label: &str, origin: &Origin, rich: Option<RichDocument>) {
        let id = self.node(Fact::Action(label.to_owned()), origin);
        if let Some(rich) = rich {
            self.presentation.rich_nodes.insert(id, rich);
        }
        self.tail = Some(self.pending(id, None, origin));
    }

    fn legacy_action(&mut self, label: &str, origin: &Origin, rich: Option<RichDocument>) {
        let id = if let Some(&id) = self.legacy_actions.get(label) {
            if let Some(pending) = self.tail.take() {
                self.connect(pending, id, origin);
            }
            id
        } else {
            let id = self.node(Fact::Action(label.to_owned()), origin);
            if let Some(rich) = rich {
                self.presentation.rich_nodes.insert(id, rich);
            }
            self.legacy_actions.insert(label.to_owned(), id);
            id
        };
        self.tail = Some(self.pending(id, None, origin));
    }

    fn step(
        &mut self,
        command: &Command,
        origin: &Origin,
        rich: impl Fn(&str, bool, bool) -> Option<RichDocument>,
    ) -> Result<(), &'static str> {
        let mut conditional_note = None;
        if let Some(syntax) = command.syntax() {
            if self.syntax.is_some_and(|previous| previous != syntax) {
                self.tail = None;
                return Err("Cannot mix current and legacy activity syntax");
            }
            self.syntax = Some(syntax);
        }
        match command {
            Command::Start => self.start(origin),
            Command::End { stop } => {
                let id = self.node(Fact::End, origin);
                if *stop {
                    self.presentation.stop_markers.insert(id);
                } else {
                    self.presentation.crossed_markers.insert(id);
                }
            }
            Command::Action { label } => self.action(label, origin, rich(label, false, true)),
            Command::Arrow { token, label } => {
                let tail = self.tail.as_mut().ok_or("Activity arrow has no source")?;
                let (_, style) =
                    crate::styles::connector::ConnectorStyle::from_activity_token(token)
                        .expect("validated Activity connector");
                tail.style = Some((style, origin.clone()));
                if let Some(label) = label {
                    tail.label = Some(label.clone());
                    tail.label_origin = Some(origin.clone());
                    tail.rich = rich(label, true, false);
                }
            }
            Command::LegacyFlow {
                arrow,
                starts,
                label,
                target,
            } => {
                if *starts {
                    self.start(origin);
                }
                let missing_source = self.tail.is_none();
                if let (Some(tail), Some(arrow)) = (&mut self.tail, arrow) {
                    let (_, style) = crate::styles::connector::ConnectorStyle::from_token(
                        arrow,
                        Some(diagrs_core::DashPattern::DOTTED),
                    )
                    .expect("validated legacy Activity connector");
                    tail.style = Some((style, origin.clone()));
                }
                if let (Some(tail), Some(label)) = (&mut self.tail, label) {
                    tail.label = Some(label.clone());
                    tail.label_origin = Some(origin.clone());
                    tail.rich = rich(label, false, false);
                }
                match target {
                    LegacyTarget::Action { label } => {
                        self.legacy_action(label, origin, rich(label, true, true));
                    }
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
                if let Some(rich) = rich(condition, false, false) {
                    self.presentation.rich_nodes.insert(id, rich);
                }
                let mut next = self.pending(id, label.as_deref(), origin);
                next.rich = label.as_deref().and_then(|label| rich(label, true, false));
                self.tail = Some(next);
                let other = self.pending(id, None, origin);
                self.branches.push(Branch {
                    decision: id,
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
                other.rich = label.as_deref().and_then(|label| rich(label, true, false));
                branch.first_exit = self.tail.replace(other);
            }
            Command::EndIf => {
                let branch = self.branches.pop().ok_or("Endif without if")?;
                conditional_note = if self.syntax == Some(Syntax::Legacy) {
                    self.note_target
                } else {
                    Some(branch.decision)
                };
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
        self.note_target = conditional_note
            .or_else(|| self.tail.as_ref().map(|pending| pending.from))
            .or(self.last_node);
        Ok(())
    }
}

pub(super) fn lower(ast: &Ast<'_>, diagnostics: &mut Vec<Diagnostic>) -> Block {
    let mut rules = crate::styles::rules(ast);
    let mut graph = Lowerer {
        legacy_arrow_stroke: crate::styles::legacy_arrow_stroke(&rules),
        presentation: presentation(&mut rules),
        ..Lowerer::default()
    };
    use crate::ast::shared::{Command as Shared, NoteBinding};
    use diagrs_core::AnnotationKind;

    let mut annotation_index = 0;
    let mut targets = Vec::new();
    let mut leading_notes = Vec::new();
    let mut current_only_notes = Vec::new();
    let mut relationship_orders = Vec::new();
    for node in ast.nodes() {
        let origin = node.origin(ast.expanded).unwrap();
        match &node.kind {
            NodeKind::Activity(command) => {
                let rich = |text: &str, from_end, blocks| {
                    let doc = if node.command_span() != &node.span {
                        let map = ast.expanded.origin_map();
                        let start = map.partition_point(|entry| {
                            entry.expanded.bytes().end < node.span.bytes().end
                        });
                        let tail = map[start + 1..].iter().take_while(|entry| {
                            entry.expanded.bytes().end <= node.command_span().bytes().end
                        });
                        action_source(ast.expanded, &map[start], tail).parse(true)
                    } else {
                        let raw = ast.expanded.text().slice(&node.span).unwrap();
                        let skip = usize::from(matches!(command, Command::Action { .. }));
                        let payload = &raw[skip..];
                        let offset = if from_end {
                            payload.rfind(text)
                        } else {
                            payload.find(text)
                        };
                        let span = offset.and_then(|offset| {
                            let start = node.span.bytes().start + skip + offset;
                            ast.expanded.text().span(start..start + text.len())
                        });
                        let mut source = LabelSource::new(ast.expanded);
                        source.append(text, span.as_ref().unwrap_or(&node.span), from_end);
                        source.parse(blocks)
                    };
                    crate::creole::styled(&doc, text).then_some(doc)
                };
                if let Err(message) = graph.step(command, origin, rich) {
                    diagnostics.push(located(origin, DiagnosticKind::Syntax, message));
                }
            }
            NodeKind::Shared(Shared::Annotation {
                kind,
                binding,
                placement,
                targets: names,
                ..
            }) => {
                let index = annotation_index;
                annotation_index += 1;
                if *kind != AnnotationKind::Note {
                    continue;
                }
                match binding {
                    NoteBinding::Relationship if graph.syntax == Some(Syntax::Legacy) => {
                        if let Some((order, ..)) = graph.flows.last() {
                            relationship_orders.push((index, *order));
                        } else {
                            diagnostics.push(located(
                                origin,
                                DiagnosticKind::Resolution,
                                "Activity note has no preceding flow",
                            ));
                        }
                    }
                    NoteBinding::Default | NoteBinding::Floating
                        if names.is_empty()
                            && matches!(placement.as_str(), "" | "left" | "right") =>
                    {
                        let current_only =
                            *binding == NoteBinding::Floating || placement.is_empty();
                        if current_only {
                            current_only_notes.push(index);
                        }
                        if let Some(node) = graph.note_target {
                            targets.push((index, node, *binding == NoteBinding::Floating));
                        } else if graph.model.nodes.is_empty() {
                            leading_notes.push((index, current_only));
                        } else {
                            diagnostics.push(located(
                                origin,
                                DiagnosticKind::Resolution,
                                "Activity note has no preceding node",
                            ));
                        }
                    }
                    _ => diagnostics.push(located(
                        origin,
                        DiagnosticKind::Unsupported,
                        "Unsupported Activity note form",
                    )),
                }
            }
            NodeKind::Recovery { .. } => {
                graph.tail = None;
                graph.last_node = None;
                graph.note_target = None;
            }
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
    graph.flows.sort_by_key(|(order, ..)| *order);
    crate::shared::collect(
        ast,
        &mut graph.presentation.document,
        |_, _| None,
        diagnostics,
        &rules,
        "activitydiagram",
    );
    let legacy = graph.syntax == Some(Syntax::Legacy);
    for (order, (index, current_only)) in leading_notes.into_iter().enumerate() {
        let annotation = &mut graph.presentation.document.annotations[index];
        if legacy {
            annotation.suppressed = current_only;
            if !current_only {
                annotation.targets.push(NodeId(0));
            }
            continue;
        }
        annotation.without_leader = true;
        annotation.suppressed = order > 0;
        if annotation.placement.is_empty() {
            annotation.placement = "left".to_owned();
        }
    }
    if legacy {
        for index in current_only_notes {
            let annotation = &graph.presentation.document.annotations[index];
            diagnostics.push(located(
                &annotation.origin,
                DiagnosticKind::Unsupported,
                "Legacy Activity notes require an explicit side and cannot float",
            ));
        }
    }
    for (index, node, floating) in targets {
        let annotation = &mut graph.presentation.document.annotations[index];
        annotation.targets.push(node);
        annotation.without_leader = floating;
        if annotation.placement.is_empty() {
            annotation.placement = "left".to_owned();
        }
    }
    for (index, order) in relationship_orders {
        if let Ok(relation) = graph
            .flows
            .binary_search_by_key(&order, |(order, ..)| *order)
        {
            graph
                .presentation
                .document
                .relationship_notes
                .insert(index, relation);
        }
    }
    for (_, flow, rich, style) in graph.flows {
        if let Some(style) = style {
            graph
                .presentation
                .flows
                .insert(graph.model.flows.len(), style);
        }
        if let Some(rich) = rich {
            graph
                .presentation
                .rich_flows
                .insert(graph.model.flows.len(), rich);
        }
        graph.model.flows.push(flow);
    }
    Block::new::<Activity>(ast.expanded.source().clone(), graph.model)
        .with_presentation(graph.presentation)
}

fn presentation(rules: &mut [diagrs_core::StyleProperty]) -> Presentation {
    for rule in rules.iter_mut() {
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
    let resolve = |kind| crate::styles::resolve(rules, "activitydiagram", kind, &[]);
    let action = resolve("activity");
    let mut diamond = resolve("diamond");
    if diamond.text.is_none() {
        diamond.text = action.text.clone();
        diamond.text_opacity = action.text_opacity.clone();
    }
    let (canvas, canvas_decoration) = crate::styles::canvas(rules, "activitydiagram");
    Presentation {
        canvas,
        canvas_decoration,
        initial: resolve("circle start"),
        stop: resolve("circle stop"),
        end: resolve("circle end"),
        action,
        diamond,
        arrow: resolve("arrow"),
        ..Presentation::default()
    }
}
