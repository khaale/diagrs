use diagrs_core::{Diagnostic, DiagnosticKind, ExpansionSpan, Origin};
use diagrs_structural::Symbol;

use crate::ExpandedBlock;

pub use crate::behavioral::{activity, state, timing};
pub use crate::structural_uml;
pub mod sequence;
pub(crate) mod sequence_numbering;
pub mod shared;

/// One diagram's syntax in command order, including explicit container boundaries.
pub struct Ast<'a> {
    pub(crate) expanded: &'a ExpandedBlock,
    pub(crate) nodes: Vec<Node>,
    pub(crate) family: DiagramKind,
}

impl Ast<'_> {
    pub fn diagram_kind(&self) -> DiagramKind {
        self.family
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
}

/// Owned syntax and its origin map for hosts that request inspection.
pub struct OwnedSyntax {
    pub expanded: ExpandedBlock,
    pub nodes: Vec<Node>,
    pub diagram_kind: DiagramKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagramKind {
    Component,
    Sequence,
    OtherStructural,
    Class,
    Object,
    UseCase,
    Deployment,
    Activity,
    State,
    Timing,
    Unknown,
}

pub struct Node {
    pub span: ExpansionSpan,
    pub kind: NodeKind,
    pub(crate) multiline: Option<Box<MultilineOrigin>>,
}

pub(crate) struct MultilineOrigin {
    span: ExpansionSpan,
    origin: Origin,
}

impl Node {
    pub fn command_span(&self) -> &ExpansionSpan {
        self.multiline
            .as_ref()
            .map_or(&self.span, |command| &command.span)
    }

    pub fn origin<'a>(&'a self, expanded: &'a ExpandedBlock) -> Option<&'a Origin> {
        self.multiline
            .as_ref()
            .map(|command| &command.origin)
            .or_else(|| expanded.origin(&self.span))
    }
}

pub enum NodeKind {
    Declaration(Declaration),
    Sequence(sequence::Command),
    Shared(shared::Command),
    Activity(activity::Command),
    State(state::Command),
    Timing(timing::Command),
    StructuralUml(structural_uml::Command),
    CloseContainer,
    Relation(Arrow),
    LayoutRequest(String),
    StyleStart,
    StyleEnd,
    StyleSelectorStart(String),
    StyleSelectorEnd,
    StyleProperty {
        selectors: Vec<String>,
        name: String,
        value: String,
    },
    Recovery {
        diagnostic: Diagnostic,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeclarationKind {
    Package,
    Component,
    Rectangle,
    Interface,
    Symbol(Symbol),
    Port,
    PortIn,
    PortOut,
}

pub struct Declaration {
    pub kind: DeclarationKind,
    pub name: String,
    pub alias: Option<String>,
    pub stereotypes: Vec<String>,
    pub opens_container: bool,
    pub color: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    Visible,
    Hidden,
}

pub use diagrs_core::Direction as DirectionHint;

pub(crate) fn direction_hint(text: &str) -> Option<DirectionHint> {
    use DirectionHint::*;
    Some(match text.to_ascii_lowercase().as_str() {
        "left" | "l" => Left,
        "right" | "r" => Right,
        "up" | "u" => Up,
        "down" | "d" => Down,
        _ => return None,
    })
}

pub(crate) fn placement_direction(
    hint: DirectionHint,
    sideways: bool,
    reverse: bool,
) -> DirectionHint {
    use DirectionHint::*;
    let direction = if sideways {
        match hint {
            Up => Left,
            Down => Right,
            Left => Up,
            Right => Down,
        }
    } else {
        hint
    };
    if reverse {
        direction.reversed()
    } else {
        direction
    }
}

pub(crate) fn shaft_length(token: &str) -> usize {
    token
        .bytes()
        .filter(|ch| matches!(ch, b'-' | b'.' | b'=' | b'~'))
        .count()
}

pub(crate) fn link_track(
    length: usize,
    hint: Option<DirectionHint>,
    sideways: bool,
    reverse: bool,
) -> diagrs_core::LinkTrack {
    use DirectionHint::*;
    let local = hint.unwrap_or(if length <= 1 { Right } else { Down });
    let min_ranks = match local {
        Left | Right => 0,
        Up | Down => length.saturating_sub(1),
    };
    diagrs_core::LinkTrack {
        direction: placement_direction(local, sideways, reverse),
        min_ranks,
        short: length == 1 || matches!(hint, Some(Left | Right)),
    }
}

pub(crate) fn conventional_layout(ast: &Ast<'_>) -> diagrs_core::ConventionalLayout {
    use diagrs_core::StructuralRouting::{Orthogonal, Spline};
    let setting = |key| {
        ast.nodes().iter().rev().find_map(|node| match &node.kind {
            NodeKind::Shared(shared::Command::SkinParam { scope, name, value })
                if scope.is_empty() && name.eq_ignore_ascii_case(key) =>
            {
                Some((node, value.as_str()))
            }
            _ => None,
        })
    };
    let spacing = |key| {
        let (node, value) = setting(key)?;
        // Java accepts unsigned decimal text within the signed integer range.
        if !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let value: i32 = value.parse().ok()?;
        (value > 0).then(|| diagrs_core::Styled {
            value: value as u32,
            origin: node.origin(ast.expanded).unwrap().clone(),
        })
    };
    diagrs_core::ConventionalLayout {
        default_direction: DirectionHint::Down,
        routing: if setting("linetype")
            .is_some_and(|(_, value)| value.eq_ignore_ascii_case("ortho"))
        {
            Orthogonal
        } else {
            Spline
        },
        node_spacing: spacing("nodesep"),
        rank_spacing: spacing("ranksep"),
        shorten_parallel_links: matches!(
            ast.diagram_kind(),
            DiagramKind::Class | DiagramKind::Object
        ),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrowHeads {
    None,
    Left,
    Right,
    Both,
}

pub struct Endpoint {
    pub name: String,
    /// Square brackets explicitly identify a component reference.
    pub bracketed: bool,
    pub symbol: Option<Symbol>,
}

pub struct Arrow {
    pub left: Endpoint,
    pub right: Endpoint,
    pub token: String,
    pub heads: ArrowHeads,
    pub left_socket: bool,
    pub right_socket: bool,
    pub visibility: Visibility,
    pub direction: Option<DirectionHint>,
    pub(crate) shaft_length: usize,
    pub label: Option<String>,
    pub(crate) style: crate::styles::connector::ConnectorStyle,
}

type Failure = (DiagnosticKind, &'static str);
use DiagnosticKind::{Syntax, Unsupported};

impl ExpandedBlock {
    pub fn parse(&self) -> Ast<'_> {
        if self.creole {
            return crate::creole::standalone(self);
        }
        let (ast, shared_description) = self.parse_uml(false);
        if shared_description {
            // A shared command can claim a State description and open a text or
            // skin block. Retry before family selection so those rows cannot
            // consume later State commands. Keep the original parse for other families.
            let (candidate, _) = self.parse_uml(true);
            if candidate.diagram_kind() == DiagramKind::State {
                return candidate;
            }
        }
        ast
    }

    fn parse_uml(&self, prefer_state_descriptions: bool) -> (Ast<'_>, bool) {
        let mut style = None::<Vec<String>>;
        let mut shared = shared::Parser::default();
        let mut shared_description = false;
        let mut opaque_depth = 0;
        let mut uml = None;
        let mut member_body = false;
        let mut class_relation = false;
        let mut deployment_group = false;
        let mut class_after_group = false;
        let mut allow_mixing = false;
        let mut mixing_selects_class = false;
        let mut class_maps = false;
        let mut component_anchor = false;
        let mut nodes = Vec::new();
        let mut evidence = FamilyEvidence::default();
        let mut behavioral = crate::behavioral::Evidence::default();
        // Shared/style commands and expansion diagnostics keep their nodes
        // when a family reparses the commands selected below.
        let mut family_commands = Vec::new();
        let mut alternate_participants = Vec::new();
        let mut uml_groups = Vec::new();
        let mut entries = self.origin_map().iter().peekable();
        let last_legend_end = self.origin_map().iter().rposition(|entry| {
            entry.diagnostic.is_none()
                && self
                    .text
                    .slice(&entry.expanded)
                    .is_some_and(shared::Parser::is_legend_end)
        });
        let mut activity_boundaries = self
            .origin_map()
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.diagnostic.is_some()
                    || self.text.slice(&entry.expanded).unwrap().ends_with(';')
            })
            .peekable();
        while let Some(entry) = entries.next() {
            let line = self.text.slice(&entry.expanded).unwrap();
            let top_level_command = entry.diagnostic.is_none()
                && !entry.jaws_payload
                && style.is_none()
                && opaque_depth == 0
                && !member_body
                && !shared.unfinished();
            let sequence_reference = top_level_command && behavioral.sequence_reference(line);
            if top_level_command && !sequence_reference && (uml.is_none() || component_anchor) {
                let activity_open = line.starts_with(':')
                    && !line.ends_with(';')
                    && (behavioral.diagram_kind() == Some(DiagramKind::Activity)
                        || !matches!(
                            command(line),
                            Ok(NodeKind::Declaration(_) | NodeKind::Relation(_))
                        ));
                if activity_open {
                    let index = self.origin_map().len() - entries.len() - 1;
                    while activity_boundaries
                        .next_if(|(at, _)| *at <= index)
                        .is_some()
                    {}
                    if let Some(&(end, boundary)) = activity_boundaries.peek() {
                        if boundary.diagnostic.is_none() {
                            let count = end - index;
                            let tail = entries.clone().take(count);
                            let kind = NodeKind::Activity(activity::multiline_action(
                                self,
                                entry,
                                tail.clone(),
                            ));
                            behavioral.observe(line, true);
                            family_commands.push(nodes.len());
                            nodes.push(Node {
                                span: entry.expanded.clone(),
                                kind,
                                multiline: Some(multiline_origin(self, entry, tail)),
                            });
                            entries.by_ref().take(count).for_each(drop);
                            continue;
                        }
                    }
                }
                if let Some((kind, count, alternate)) = multiline_label(self, line, entries.clone())
                {
                    if let Some(alternate) = alternate {
                        alternate_participants.push((nodes.len(), alternate));
                    }
                    family_commands.push(nodes.len());
                    match &kind {
                        NodeKind::Sequence(_) => evidence.observe(line, None),
                        _ => {
                            component_anchor |= matches!(
                                &kind,
                                NodeKind::Declaration(Declaration {
                                    kind: DeclarationKind::Component,
                                    ..
                                })
                            );
                            evidence.observe(line, Some(&kind));
                        }
                    }
                    let multiline = matches!(
                        &kind,
                        NodeKind::Declaration(Declaration {
                            kind: DeclarationKind::Symbol(_),
                            ..
                        })
                    )
                    .then(|| multiline_origin(self, entry, entries.clone().take(count)));
                    nodes.push(Node {
                        span: entry.expanded.clone(),
                        kind,
                        multiline,
                    });
                    entries.by_ref().take(count).for_each(drop);
                    continue;
                }
            }
            let result = if let Some(diagnostic) = &entry.diagnostic {
                Ok(NodeKind::Recovery {
                    diagnostic: diagnostic.clone(),
                })
            } else if entry.jaws_payload {
                if shared.in_side_note() {
                    Ok(NodeKind::Shared(shared::Command::TextLine(line.to_owned())))
                } else {
                    Err((Syntax, "Literal note text requires a multiline note"))
                }
            } else if sequence_reference {
                evidence.sequence_command = true;
                evidence.explicit_sequence = true;
                family_commands.push(nodes.len());
                Err((Unsupported, "Unsupported sequence reference"))
            } else if member_body {
                // Member text belongs to the classifier, even when it resembles
                // a shared directive or another family's command.
                family_commands.push(nodes.len());
                member_body = line != "}";
                Err((Unsupported, "Content of an unsupported command block"))
            } else if opaque_depth > 0 {
                family_commands.push(nodes.len());
                opaque_depth += brace_delta(line);
                Err((Unsupported, "Content of an unsupported command block"))
            } else if let Some(selectors) = &mut style {
                let item = style_line(line, selectors);
                if line == "</style>" {
                    style = None;
                }
                item
            } else if let Some((state, text)) = (prefer_state_descriptions && top_level_command)
                .then(|| state::description(line))
                .flatten()
            {
                Ok(NodeKind::State(state::Command::Description {
                    state: state.to_owned(),
                    text: text.to_owned(),
                }))
            } else if let Some(command) = shared.command(
                line,
                last_legend_end.is_some_and(|end| end >= self.origin_map().len() - entries.len()),
            ) {
                shared_description |= top_level_command && state::description(line).is_some();
                if matches!(
                    command,
                    Ok(NodeKind::Shared(shared::Command::GroupStart {
                        sequence: false,
                        ..
                    }))
                ) {
                    uml_groups.push(nodes.len());
                }
                if matches!(
                    &command,
                    Ok(NodeKind::Shared(shared::Command::GroupStart {
                        sequence: true,
                        ..
                    }))
                ) {
                    evidence.sequence_command = true;
                    evidence.explicit_sequence = true;
                }
                if matches!(
                    &command,
                    Ok(NodeKind::Shared(shared::Command::Annotation {
                        binding: shared::NoteBinding::CompactSide,
                        ..
                    }))
                ) {
                    evidence.sequence_command = true;
                }
                command
            } else if line == "<style>" {
                style = Some(Vec::new());
                Ok(NodeKind::StyleStart)
            } else {
                let item = command(line);
                if !matches!(item, Ok(NodeKind::LayoutRequest(_))) {
                    family_commands.push(nodes.len());
                    let actor_shorthand = shorthand_name(line)
                        .is_some_and(|(symbol, _, _)| symbol == Symbol::Actor)
                        && (!line.ends_with(';') || matches!(item, Ok(NodeKind::Relation(_))));
                    if structural_uml::allow_mixing(line) {
                        allow_mixing = true;
                        mixing_selects_class |= !evidence.explicit_sequence
                            && behavioral.diagram_kind() != Some(DiagramKind::State);
                    }
                    behavioral.observe(line, !actor_shorthand);
                    if let Some(kind) = structural_uml::evidence(line) {
                        class_maps |= kind == DiagramKind::Class && structural_uml::opens_map(line);
                        if uml.is_none() {
                            deployment_group = kind == DiagramKind::Deployment
                                && structural_uml::opens_package(line);
                            uml = Some(kind);
                        } else if deployment_group && kind == DiagramKind::Class {
                            class_after_group = true;
                            uml = Some(kind);
                        } else if kind == DiagramKind::Deployment
                            && !structural_uml::opens_package(line)
                        {
                            // A node enclosure alone is shared with Class, while a
                            // Deployment leaf can settle the family before a later classifier.
                            deployment_group = false;
                        }
                    }
                    if uml.is_none() {
                        class_relation |= structural_uml::class_relation_evidence(line);
                    }
                    component_anchor |= matches!(
                        &item,
                        Ok(NodeKind::Declaration(Declaration {
                            kind: DeclarationKind::Component
                                | DeclarationKind::Port
                                | DeclarationKind::PortIn
                                | DeclarationKind::PortOut,
                            ..
                        }))
                    );
                    // An interface body can precede the first Class anchor.
                    // Keep member text out of family and shared-command detection.
                    if (!component_anchor || allow_mixing)
                        && matches!(uml, None | Some(DiagramKind::Class | DiagramKind::Object))
                        && structural_uml::opens_member_body(line)
                    {
                        member_body = true;
                    }
                }
                if (item.is_err() || line.starts_with('['))
                    && sequence::is_supported_message(self, &entry.expanded, line)
                {
                    evidence.sequence = true;
                } else {
                    evidence.observe(line, item.as_ref().ok());
                }
                if let Err((kind, _)) = item {
                    // Once structural UML is identified, an unsupported body
                    // can contain tokens that resemble another family's commands.
                    if (kind != DiagnosticKind::Unrecognized || uml.is_some() || class_relation)
                        && !member_body
                        && !structural_uml::opens_package(line)
                        && line.ends_with('{')
                        && !matches!(
                            state::parse(line),
                            Some(state::Command::State {
                                composite: true,
                                ..
                            })
                        )
                    {
                        opaque_depth = 1;
                    }
                }
                item
            };
            let kind = result.unwrap_or_else(|(kind, message)| NodeKind::Recovery {
                diagnostic: Diagnostic::located(kind, message, entry.origin.location().clone()),
            });
            nodes.push(Node {
                span: entry.expanded.clone(),
                kind,
                multiline: None,
            });
        }
        if style.is_some() {
            if let Some(open) = nodes
                .iter_mut()
                .rev()
                .find(|node| matches!(node.kind, NodeKind::StyleStart))
            {
                open.kind = NodeKind::Recovery {
                    diagnostic: Diagnostic::located(
                        Syntax,
                        "Missing </style>",
                        self.origin(&open.span).unwrap().location().clone(),
                    ),
                };
            }
        }
        if shared.unfinished() {
            if let Some(node) = nodes.iter().rev().find(|node| {
                matches!(
                    &node.kind,
                    NodeKind::Shared(
                        shared::Command::Annotation { .. }
                            | shared::Command::Sprite { .. }
                            | shared::Command::SkinStart(_)
                    )
                )
            }) {
                // Leave the authored command available and report the incomplete block.
                nodes.push(Node {
                    span: node.span.clone(),
                    multiline: None,
                    kind: NodeKind::Recovery {
                        diagnostic: Diagnostic::located(
                            Syntax,
                            "Unclosed shared command",
                            self.origin(&node.span).unwrap().location().clone(),
                        ),
                    },
                });
            }
        }
        let mixed_class = mixing_selects_class
            && matches!(behavioral.diagram_kind(), None | Some(DiagramKind::State));
        let uml = uml
            .or_else(|| class_relation.then_some(DiagramKind::Class))
            .filter(|kind| {
                !component_anchor
                    || *kind == DiagramKind::Class && (allow_mixing || class_after_group)
            });
        let family = if mixed_class {
            DiagramKind::Class
        } else {
            behavioral.diagram_kind().or(uml).unwrap_or_else(|| {
                let fallback = evidence.diagram_kind();
                if fallback == DiagramKind::Unknown
                    && family_commands.is_empty()
                    && nodes
                        .iter()
                        .any(|node| structural_uml::class_presentation(&node.kind))
                {
                    DiagramKind::Class
                } else {
                    fallback
                }
            })
        };
        if matches!(
            family,
            DiagramKind::Activity | DiagramKind::State | DiagramKind::Timing
        ) {
            for index in family_commands {
                let node = &mut nodes[index];
                if family == DiagramKind::Activity && matches!(node.kind, NodeKind::Activity(_)) {
                    continue;
                }
                let line = self.text.slice(&node.span).unwrap();
                node.kind =
                    crate::behavioral::parse(family, line).unwrap_or_else(|| NodeKind::Recovery {
                        diagnostic: Diagnostic::located(
                            Unsupported,
                            "Unsupported behavioral command",
                            self.origin(&node.span).unwrap().location().clone(),
                        ),
                    });
            }
        } else if structural_uml::recognizes(family) {
            let mut parser = structural_uml::Parser::new(class_maps);
            family_commands.extend(uml_groups);
            family_commands.sort_unstable();
            for index in family_commands {
                let node = &mut nodes[index];
                node.kind = parser.parse(family, self, &node.span);
            }
        } else if family == DiagramKind::Sequence {
            for (index, declaration) in alternate_participants {
                nodes[index].kind = NodeKind::Sequence(declaration);
                nodes[index].multiline = None;
            }
            nodes = sequence::parse(self, nodes);
        }
        (
            Ast {
                expanded: self,
                nodes,
                family,
            },
            shared_description,
        )
    }
}

#[derive(Default)]
struct FamilyEvidence {
    component: bool,
    structural_arrow: bool,
    other_structural: bool,
    sequence: bool,
    sequence_command: bool,
    explicit_sequence: bool,
}

impl FamilyEvidence {
    fn observe(&mut self, line: &str, kind: Option<&NodeKind>) {
        match kind {
            Some(NodeKind::Declaration(Declaration {
                kind:
                    DeclarationKind::Symbol(
                        Symbol::Actor
                        | Symbol::Boundary
                        | Symbol::Collections
                        | Symbol::Control
                        | Symbol::Database
                        | Symbol::Entity
                        | Symbol::Queue,
                    ),
                opens_container: false,
                ..
            })) if !line.starts_with(':') => self.sequence_command = true,
            Some(NodeKind::Declaration(_)) => self.component = true,
            Some(NodeKind::Relation(arrow)) => {
                if arrow.left_socket
                    || arrow.right_socket
                    || arrow.left.bracketed
                    || arrow.right.bracketed
                    || arrow.left.symbol.is_some()
                    || arrow.right.symbol.is_some()
                {
                    self.component = true;
                } else if arrow.direction.is_some()
                    || arrow.token.contains('.')
                    || arrow.heads == ArrowHeads::None
                {
                    self.structural_arrow = true;
                } else {
                    self.sequence = true;
                }
            }
            None => {
                let keyword = line.split_whitespace().next().unwrap_or_default();
                match keyword.to_ascii_lowercase().as_str() {
                    "component" | "package" | "interface" | "()" | "port" | "portin"
                    | "portout" => self.component = true,
                    "class" | "object" | "rectangle" | "node" | "usecase" => {
                        self.other_structural = true;
                    }
                    "participant" | "actor" | "boundary" | "control" | "entity" | "queue"
                    | "collections" | "database" | "activate" | "deactivate" | "alt" | "opt"
                    | "loop" | "par" | "par2" | "group" | "break" | "critical" | "partition"
                    | "autonumber" | "autoactivate" | "create" | "destroy" => {
                        self.sequence_command = true;
                        self.explicit_sequence |= keyword.eq_ignore_ascii_case("participant");
                    }
                    _ => {
                        self.sequence |= sequence::divider_body(line).is_some()
                            || sequence::is_message(line)
                            || sequence::activation_shorthand(line).is_some()
                    }
                }
                self.other_structural |= line.starts_with('(') && !line.starts_with("()");
            }
            _ => {}
        }
    }

    fn diagram_kind(&self) -> DiagramKind {
        if self.component {
            DiagramKind::Component
        } else if self.other_structural || (self.structural_arrow && !self.sequence_command) {
            DiagramKind::OtherStructural
        } else if self.sequence || self.sequence_command {
            DiagramKind::Sequence
        } else {
            DiagramKind::Unknown
        }
    }
}

// A multiline declaration is one syntax node. The original command lines remain
// independently addressable in the expansion map for rich-label source spans.
fn multiline_label<'a>(
    expanded: &ExpandedBlock,
    opening: &str,
    entries: impl Iterator<Item = &'a crate::OriginEntry> + Clone,
) -> Option<(NodeKind, usize, Option<sequence::Command>)> {
    let (keyword, tail) = opening.split_once(char::is_whitespace)?;
    let structural = declaration_kind(keyword).is_some();
    if !structural && !sequence::is_participant_keyword(keyword) {
        return None;
    }
    let bracketed = opening.ends_with('[');
    let (unclosed_quote, _) = opening.chars().fold((false, false), |(quote, escape), ch| {
        (
            if escape || ch != '"' { quote } else { !quote },
            ch == '\\' && !escape,
        )
    });
    if !(bracketed || unclosed_quote) {
        return None;
    }
    let mut whole = opening.to_owned();
    for (index, entry) in entries.enumerate() {
        if entry.diagnostic.is_some() {
            break;
        }
        let line = expanded.text().slice(&entry.expanded)?;
        whole.push('\n');
        whole.push_str(line);
        if bracketed && line != "]" || !bracketed && !line.contains('"') {
            continue;
        }
        let input = match (bracketed, structural) {
            (true, _) => tail.trim_end().strip_suffix('[')?.trim_end(),
            (false, _) => whole[keyword.len()..].trim_start(),
        };
        let payload = bracketed.then(|| {
            whole[opening.len() + 1..]
                .trim_end_matches(']')
                .trim_end_matches('\n')
                .to_owned()
        });
        let mut participant = sequence::multiline_participant(keyword, input, payload.clone());
        let kind = if structural {
            let mut item = match command(&format!("{keyword} {input}")).ok()? {
                NodeKind::Declaration(item) => item,
                _ => return None,
            };
            if let Some(payload) = payload {
                let name = std::mem::replace(&mut item.name, payload);
                item.alias.get_or_insert(name);
            }
            NodeKind::Declaration(item)
        } else {
            NodeKind::Sequence(participant.take()?)
        };
        return Some((kind, index + 1, if structural { participant } else { None }));
    }
    None
}

fn declaration_kind(keyword: &str) -> Option<DeclarationKind> {
    match keyword {
        "package" => Some(DeclarationKind::Package),
        "component" => Some(DeclarationKind::Component),
        "rectangle" => Some(DeclarationKind::Rectangle),
        "interface" | "()" => Some(DeclarationKind::Interface),
        "action" => Some(DeclarationKind::Symbol(Symbol::Action)),
        "actor" => Some(DeclarationKind::Symbol(Symbol::Actor)),
        "actor/" => Some(DeclarationKind::Symbol(Symbol::ActorBusiness)),
        "agent" => Some(DeclarationKind::Symbol(Symbol::Agent)),
        "artifact" => Some(DeclarationKind::Symbol(Symbol::Artifact)),
        "boundary" => Some(DeclarationKind::Symbol(Symbol::Boundary)),
        "card" => Some(DeclarationKind::Symbol(Symbol::Card)),
        "circle" => Some(DeclarationKind::Symbol(Symbol::Circle)),
        "cloud" => Some(DeclarationKind::Symbol(Symbol::Cloud)),
        "collections" => Some(DeclarationKind::Symbol(Symbol::Collections)),
        "control" => Some(DeclarationKind::Symbol(Symbol::Control)),
        "database" => Some(DeclarationKind::Symbol(Symbol::Database)),
        "entity" => Some(DeclarationKind::Symbol(Symbol::Entity)),
        "file" => Some(DeclarationKind::Symbol(Symbol::File)),
        "folder" => Some(DeclarationKind::Symbol(Symbol::Folder)),
        "frame" => Some(DeclarationKind::Symbol(Symbol::Frame)),
        "hexagon" => Some(DeclarationKind::Symbol(Symbol::Hexagon)),
        "label" => Some(DeclarationKind::Symbol(Symbol::Label)),
        "node" => Some(DeclarationKind::Symbol(Symbol::Node)),
        "person" => Some(DeclarationKind::Symbol(Symbol::Person)),
        "process" => Some(DeclarationKind::Symbol(Symbol::Process)),
        "queue" => Some(DeclarationKind::Symbol(Symbol::Queue)),
        "stack" => Some(DeclarationKind::Symbol(Symbol::Stack)),
        "storage" => Some(DeclarationKind::Symbol(Symbol::Storage)),
        "usecase" => Some(DeclarationKind::Symbol(Symbol::UseCase)),
        "usecase/" => Some(DeclarationKind::Symbol(Symbol::UseCaseBusiness)),
        "port" => Some(DeclarationKind::Port),
        "portin" => Some(DeclarationKind::PortIn),
        "portout" => Some(DeclarationKind::PortOut),
        _ => None,
    }
}

fn multiline_origin<'a>(
    expanded: &ExpandedBlock,
    first: &crate::OriginEntry,
    entries: impl Iterator<Item = &'a crate::OriginEntry>,
) -> Box<MultilineOrigin> {
    let mut origin = first.origin.clone();
    let file = expanded
        .files()
        .iter()
        .find(|file| file.slice(&origin.authored).is_some());
    let mut contiguous = file.is_some();
    let mut authored_end = origin.authored.bytes().end;
    let mut expanded_end = first.expanded.bytes().end;
    for entry in entries {
        let authored = &entry.origin.authored;
        contiguous &= file.is_some_and(|file| file.slice(authored).is_some())
            && authored.bytes().start >= authored_end
            && entry.origin.invocations == origin.invocations
            && entry.origin.includes == origin.includes;
        authored_end = authored.bytes().end;
        expanded_end = entry.expanded.bytes().end;
    }
    if let Some(file) = file.filter(|_| contiguous) {
        origin.authored = file
            .span(origin.authored.bytes().start..authored_end)
            .unwrap();
    }
    let span = expanded
        .text()
        .span(first.expanded.bytes().start..expanded_end)
        .unwrap();
    Box::new(MultilineOrigin { span, origin })
}

fn command(line: &str) -> Result<NodeKind, Failure> {
    if line == "}" {
        return Ok(NodeKind::CloseContainer);
    }
    let mut words = line.split_whitespace();
    let keyword = words.next().unwrap_or_default();
    let rest = line[keyword.len()..].trim_start();
    if keyword == "!pragma" {
        if let Some((pragma, value)) = rest.split_once(char::is_whitespace) {
            let value = value.trim();
            if pragma.eq_ignore_ascii_case("layout")
                && !value.is_empty()
                && !value.contains(char::is_whitespace)
            {
                return Ok(NodeKind::LayoutRequest(value.to_owned()));
            }
        }
        return Err((Unsupported, "Unsupported pragma"));
    }
    if let Some(kind) = declaration_kind(keyword)
        .filter(|kind| !matches!(kind, DeclarationKind::Symbol(_)) || arrow_token(rest).is_none())
    {
        return declaration(kind, rest).map(NodeKind::Declaration);
    }
    if let Some(arrow) = relation(line)? {
        return Ok(NodeKind::Relation(arrow));
    }
    if line.starts_with('"')
        && name_token(line).is_ok_and(|(_, tail)| use_case_alias(tail).is_some())
    {
        return declaration(DeclarationKind::Symbol(Symbol::UseCase), line)
            .map(NodeKind::Declaration);
    }
    if let Some((symbol, name, suffix)) = shorthand_name(line).filter(|_| !line.ends_with(';')) {
        let input = format!("\"{name}\" {suffix}");
        return declaration(DeclarationKind::Symbol(symbol), &input).map(NodeKind::Declaration);
    }
    if line.starts_with('[') {
        return declaration(DeclarationKind::Component, line).map(NodeKind::Declaration);
    }
    if matches!(
        keyword,
        "note"
            | "hnote"
            | "rnote"
            | "skinparam"
            | "title"
            | "legend"
            | "class"
            | "object"
            | "participant"
            | "alt"
            | "else"
            | "end"
            | "loop"
            | "activate"
            | "deactivate"
            | "hide"
            | "show"
            | "together"
            | "left"
            | "top"
            | "caption"
            | "footer"
            | "header"
            | "sprite"
    ) {
        Err((
            Unsupported,
            "Recognized command outside the component subset",
        ))
    } else {
        Err((
            DiagnosticKind::Unrecognized,
            "Unrecognized PlantUML command",
        ))
    }
}

pub(crate) fn mixed_component(line: &str) -> Option<Declaration> {
    match command(line).ok()? {
        NodeKind::Declaration(item) if item.kind == DeclarationKind::Component => Some(item),
        _ => None,
    }
}

fn declaration(kind: DeclarationKind, input: &str) -> Result<Declaration, Failure> {
    if input == "{" && matches!(kind, DeclarationKind::Package | DeclarationKind::Component) {
        return Err((
            Unsupported,
            "Anonymous container is outside the component subset",
        ));
    }
    let (mut name, mut rest) =
        name_token(input).map_err(|_| (Syntax, "Expected a complete declaration name"))?;
    let mut alias = None;
    let mut stereotypes = Vec::new();
    loop {
        if let Some(tail) = rest
            .strip_prefix("as")
            .filter(|tail| tail.starts_with(char::is_whitespace))
        {
            if alias.is_some() {
                return Err((Unsupported, "Multiple aliases on one declaration"));
            }
            let parenthesized = (kind == DeclarationKind::Symbol(Symbol::UseCase)
                && input.starts_with('"'))
            .then(|| use_case_alias(rest))
            .flatten();
            let (value, tail) = parenthesized
                .map(Ok)
                .unwrap_or_else(|| name_token(tail.trim_start()))
                .map_err(|_| (Syntax, "Expected a name after 'as'"))?;
            let delimited_name = input.starts_with(['"', '[']);
            let delimited_rhs = rest[2..].trim_start().starts_with(['"', '[']);
            if delimited_name && delimited_rhs {
                return Err((Unsupported, "Two quoted names in one declaration"));
            }
            // PlantUML accepts both `"Display" as Alias` and `Alias as "Display"`.
            if delimited_rhs {
                alias = Some(std::mem::replace(&mut name, value).to_owned());
            } else {
                alias = Some(value.to_owned());
            }
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix("<<") {
            let (role, tail) = tail
                .split_once(">>")
                .ok_or((Syntax, "Unclosed stereotype"))?;
            if role.trim().is_empty() {
                return Err((Unsupported, "Empty stereotype"));
            }
            stereotypes.push(role.trim().to_owned());
            rest = tail.trim_start();
        } else {
            break;
        }
    }
    let mut color = None;
    while !rest.is_empty() {
        if let Some(tail) = after_link(rest) {
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix('#') {
            let end = tail
                .find(|ch: char| {
                    ch.is_whitespace() || ch == '{' && kind == DeclarationKind::Symbol(Symbol::Node)
                })
                .unwrap_or(tail.len());
            color = Some(rest[..end + 1].to_owned());
            rest = tail[end..].trim_start();
        } else {
            break;
        }
    }
    let opens_container = rest == "{";
    let can_contain = match kind {
        DeclarationKind::Component | DeclarationKind::Package | DeclarationKind::Rectangle => true,
        DeclarationKind::Symbol(symbol) => symbol.can_contain(),
        _ => false,
    };
    if !(rest.is_empty() || (opens_container && can_contain)) {
        return Err((Unsupported, "Unsupported declaration suffix"));
    }
    Ok(Declaration {
        kind,
        name: name.to_owned(),
        alias,
        stereotypes,
        opens_container,
        color,
    })
}

fn use_case_alias(input: &str) -> Option<(&str, &str)> {
    let tail = input.strip_prefix("as")?;
    if !tail.starts_with(char::is_whitespace) {
        return None;
    }
    let tail = tail.trim_start().strip_prefix('(')?;
    let (alias, _) = name_token(tail).ok()?;
    // Whitespace inside the parentheses is part of the Java alias.
    let rest = tail.strip_prefix(alias)?.strip_prefix(')')?;
    Some((alias, rest.trim_start()))
}

pub(super) fn after_link(text: &str) -> Option<&str> {
    let (_, tail) = text.strip_prefix("[[")?.split_once("]]")?;
    Some(tail.trim_start())
}

pub(super) fn name_token(input: &str) -> Result<(&str, &str), ()> {
    if let Some(first) = input.chars().next() {
        let close = match first {
            '"' => Some('"'),
            '[' => Some(']'),
            _ => None,
        };
        if let Some(close) = close {
            let mut escaped = false;
            for (offset, ch) in input.char_indices().skip(1) {
                if ch == close && !escaped && offset > 1 {
                    return Ok((&input[1..offset], input[offset + 1..].trim_start()));
                }
                if ch == close && !escaped {
                    break;
                }
                escaped = ch == '\\' && !escaped;
            }
            return Err(());
        }
    }
    let mut chars = input.char_indices().peekable();
    let mut end = 0;
    while let Some((offset, ch)) = chars.next() {
        let qualified = ch == '.'
            && end > 0
            && chars
                .peek()
                .is_some_and(|(_, next)| next.is_alphanumeric() || *next == '_');
        if ch.is_alphanumeric() || ch == '_' || qualified {
            end = offset + ch.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return Err(());
    }
    Ok((&input[..end], input[end..].trim_start()))
}

fn shorthand_name(line: &str) -> Option<(Symbol, &str, &str)> {
    let (symbol, closing, body) = if let Some(tail) = line.strip_prefix(':') {
        (Symbol::Actor, ':', tail)
    } else {
        (Symbol::UseCase, ')', line.strip_prefix('(')?)
    };
    let (name, suffix) = body.split_once(closing)?;
    (!matches!(name, "" | "*")).then_some((symbol, name, suffix.trim_start()))
}

fn endpoint_token(input: &str) -> Result<(Endpoint, &str), ()> {
    if let Some((symbol, name, tail)) = shorthand_name(input) {
        return Ok((
            Endpoint {
                name: name.to_owned(),
                bracketed: false,
                symbol: Some(symbol),
            },
            tail,
        ));
    }
    let (name, tail) = name_token(input)?;
    Ok((
        Endpoint {
            name: name.to_owned(),
            bracketed: input.starts_with('['),
            symbol: None,
        },
        tail,
    ))
}

fn relation(line: &str) -> Result<Option<Arrow>, Failure> {
    let Ok((left, tail)) = endpoint_token(line) else {
        return Ok(None);
    };
    let input = tail;
    let left_socket = tail.starts_with(')');
    let body = tail.strip_prefix(')').unwrap_or(tail);
    let Some((line_token, tail)) = arrow_token(body) else {
        return Ok(None);
    };
    let (bare, mut style) =
        crate::styles::connector::ConnectorStyle::from_description_token(line_token)
            .ok_or((Unsupported, "Unsupported arrow style"))?;
    let (heads, direction) =
        arrow_modifiers(&bare).ok_or((Unsupported, "Unsupported arrow form or modifier"))?;
    style.punctuation(&bare);
    if left_socket && heads != ArrowHeads::None {
        return Err((
            Unsupported,
            "Socket links cannot also carry dependency heads",
        ));
    }
    // A glued opening parenthesis can be a socket marker or the start of
    // a use-case endpoint. Prefer the socket only when a whole endpoint
    // and optional label remain after it, so label text cannot choose the form.
    let socket_endpoint = (heads == ArrowHeads::None && body[line_token.len()..].starts_with('('))
        .then(|| endpoint_token(tail[1..].trim_start()).ok())
        .flatten()
        .filter(|(_, suffix)| suffix.is_empty() || suffix.starts_with(':'));
    let right_socket = socket_endpoint.is_some();
    let (right, tail) = if let Some(endpoint) = socket_endpoint {
        endpoint
    } else {
        endpoint_token(tail).map_err(|_| {
            if tail.is_empty() {
                (Syntax, "Expected an arrow endpoint")
            } else {
                (Unsupported, "Unsupported arrow endpoint")
            }
        })?
    };
    let token = &input[..line_token.len() + usize::from(left_socket)];
    let token = if right_socket {
        format!("{token}(")
    } else {
        token.to_owned()
    };
    let (color, tail) = crate::styles::connector::split_suffix(tail);
    if let Some(color) = color {
        style
            .trailing_color(color)
            .ok_or((Unsupported, "Unsupported arrow color"))?;
    }
    let label = if tail.is_empty() {
        None
    } else if let Some(label) = tail.strip_prefix(':') {
        Some(label.trim().to_owned())
    } else {
        return Err((Unsupported, "Unsupported arrow suffix"));
    };
    Ok(Some(Arrow {
        shaft_length: shaft_length(&bare),
        left,
        right,
        token,
        left_socket,
        right_socket,
        heads,
        visibility: if style.hidden {
            Visibility::Hidden
        } else {
            Visibility::Visible
        },
        direction,
        label,
        style,
    }))
}

fn arrow_token(input: &str) -> Option<(&str, &str)> {
    let body = input.strip_prefix('<').unwrap_or(input);
    let body = body.strip_prefix('<').unwrap_or(body);
    let mut tail = body.trim_start_matches(['-', '.', '~', '=']);
    if body.len() == tail.len() {
        return None;
    }
    loop {
        if let Some((modifiers, suffix)) = tail.strip_prefix('[').and_then(|s| s.split_once(']')) {
            // With no second shaft or right head, a bracket can still be a
            // modifier if a complete endpoint follows it.
            let ends_shaft = crate::styles::connector::ConnectorStyle::parse_description(modifiers)
                .is_some()
                && endpoint_token(suffix.trim_start())
                    .is_ok_and(|(_, rest)| rest.is_empty() || rest.starts_with(['#', ':']));
            if ends_shaft
                || suffix.starts_with(['-', '.', '~', '=', '>'])
                || suffix.find(['-', '.', '~', '=']).is_some_and(|end| {
                    end > 0 && suffix[..end].chars().all(|ch| ch.is_ascii_alphabetic())
                })
            {
                tail = suffix;
                continue;
            }
        }
        let after_letters = tail.trim_start_matches(|ch: char| ch.is_ascii_alphabetic());
        if after_letters.starts_with(['-', '.', '~', '=']) {
            tail = after_letters.trim_start_matches(['-', '.', '~', '=']);
        } else if after_letters != tail
            && after_letters
                .strip_prefix('[')
                .and_then(|value| value.split_once(']'))
                .is_some_and(|(_, shaft)| shaft.starts_with(['-', '.', '~', '=']))
        {
            tail = after_letters;
        } else {
            break;
        }
    }
    if let Some(after) = tail.strip_prefix('>') {
        tail = after.strip_prefix('>').unwrap_or(after);
    }
    let end = input.len() - tail.len();
    Some((&input[..end], tail.trim_start()))
}

fn arrow_modifiers(token: &str) -> Option<(ArrowHeads, Option<DirectionHint>)> {
    let left = token.starts_with('<');
    let right = token.ends_with('>');
    let heads = match (left, right) {
        (true, true) => ArrowHeads::Both,
        (true, false) => ArrowHeads::Left,
        (false, true) => ArrowHeads::Right,
        (false, false) => ArrowHeads::None,
    };
    let mut body = token.trim_start_matches('<').trim_end_matches('>');
    let mut direction = None;
    while !body.is_empty() {
        let rest = body.trim_start_matches(['-', '.', '~', '=']);
        if rest.len() != body.len() {
            body = rest;
        } else if direction.is_none() {
            let end = body
                .find(|ch: char| !ch.is_ascii_alphabetic())
                .unwrap_or(body.len());
            direction = Some(direction_hint(&body[..end])?);
            body = &body[end..];
        } else {
            return None;
        }
    }
    Some((heads, direction))
}

pub(crate) fn brace_delta(line: &str) -> i32 {
    let mut quoted = false;
    line.chars()
        .map(|ch| match ch {
            '"' => {
                quoted = !quoted;
                0
            }
            '{' if !quoted => 1,
            '}' if !quoted => -1,
            _ => 0,
        })
        .sum()
}

pub(crate) fn style_line(line: &str, selectors: &mut Vec<String>) -> Result<NodeKind, Failure> {
    if line == "</style>" {
        return if selectors.is_empty() {
            Ok(NodeKind::StyleEnd)
        } else {
            Err((Syntax, "Unclosed style selector"))
        };
    }
    if let Some(selector) = line.strip_suffix('{') {
        let selector = selector.trim();
        if selector.is_empty() {
            return Err((Syntax, "Expected a style selector"));
        }
        selectors.push(selector.to_owned());
        return Ok(NodeKind::StyleSelectorStart(selector.to_owned()));
    }
    if line == "}" {
        if selectors.pop().is_none() {
            return Err((Syntax, "Unexpected style selector close"));
        }
        return Ok(NodeKind::StyleSelectorEnd);
    }
    let (name, value) = line
        .split_once(|ch: char| ch.is_whitespace() || ch == ':')
        .ok_or((Syntax, "Expected a style property and value"))?;
    let value = value.trim().strip_prefix(':').unwrap_or(value.trim());
    let value = value.trim_end_matches(';').trim();
    if selectors.is_empty() || value.contains(['{', '}']) {
        return Err((Unsupported, "Unsupported style rule"));
    }
    Ok(NodeKind::StyleProperty {
        selectors: selectors.clone(),
        name: name.to_owned(),
        value: value.trim().to_owned(),
    })
}
