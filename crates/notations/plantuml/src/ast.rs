use diagrs_core::{Diagnostic, DiagnosticKind, ExpansionSpan};

use crate::ExpandedBlock;

/// One diagram's syntax in command order, including explicit container boundaries.
pub struct Ast<'a> {
    pub(crate) expanded: &'a ExpandedBlock,
    pub(crate) nodes: Vec<Node>,
}

impl Ast<'_> {
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
}

pub struct Node {
    pub span: ExpansionSpan,
    pub kind: NodeKind,
}

pub enum NodeKind {
    Declaration(Declaration),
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
    Interface,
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
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    Visible,
    Hidden,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectionHint {
    Left,
    Right,
    Up,
    Down,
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
}

pub struct Arrow {
    pub left: Endpoint,
    pub right: Endpoint,
    pub token: String,
    pub heads: ArrowHeads,
    pub visibility: Visibility,
    pub direction: Option<DirectionHint>,
    pub label: Option<String>,
}

type Failure = (DiagnosticKind, &'static str);
use DiagnosticKind::{Syntax, Unsupported};

impl ExpandedBlock {
    pub fn parse(&self) -> Ast<'_> {
        let mut style = None::<Vec<String>>;
        let mut opaque_end = None;
        let mut opaque_depth = 0;
        let mut nodes = Vec::new();
        for entry in self.origin_map() {
            let line = self.text.slice(&entry.expanded).unwrap();
            let result = if let Some(diagnostic) = &entry.diagnostic {
                Ok(NodeKind::Recovery {
                    diagnostic: diagnostic.clone(),
                })
            } else if let Some(end) = opaque_end {
                if line == end {
                    opaque_end = None;
                }
                Err((Unsupported, "Content of an unsupported command block"))
            } else if opaque_depth > 0 {
                opaque_depth += brace_delta(line);
                Err((Unsupported, "Content of an unsupported command block"))
            } else if let Some(selectors) = &mut style {
                let item = style_line(line, selectors);
                if line == "</style>" {
                    style = None;
                }
                item
            } else if line == "<style>" {
                style = Some(Vec::new());
                Ok(NodeKind::StyleStart)
            } else {
                let item = command(line);
                if let Err((kind, _)) = item {
                    let keyword = line.split_whitespace().next().unwrap_or_default();
                    if keyword == "note" && !line.contains(':') && !line.ends_with('{') {
                        opaque_end = Some("end note");
                    } else if kind != DiagnosticKind::Unrecognized && line.ends_with('{') {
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
        Ast {
            expanded: self,
            nodes,
        }
    }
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
    let declaration_kind = match keyword {
        "package" => Some(DeclarationKind::Package),
        "component" => Some(DeclarationKind::Component),
        "interface" | "()" => Some(DeclarationKind::Interface),
        "port" => Some(DeclarationKind::Port),
        "portin" => Some(DeclarationKind::PortIn),
        "portout" => Some(DeclarationKind::PortOut),
        _ => None,
    };
    if let Some(kind) = declaration_kind {
        return declaration(kind, rest).map(NodeKind::Declaration);
    }
    if let Some(arrow) = relation(line)? {
        return Ok(NodeKind::Relation(arrow));
    }
    if line.starts_with('[') {
        return declaration(DeclarationKind::Component, line).map(NodeKind::Declaration);
    }
    if matches!(
        keyword,
        "note"
            | "skinparam"
            | "title"
            | "legend"
            | "class"
            | "object"
            | "actor"
            | "usecase"
            | "rectangle"
            | "node"
            | "database"
            | "folder"
            | "frame"
            | "participant"
            | "boundary"
            | "control"
            | "entity"
            | "queue"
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
            let (value, tail) = name_token(tail.trim_start())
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
    let opens_container = rest == "{";
    if !(rest.is_empty()
        || (opens_container
            && matches!(kind, DeclarationKind::Component | DeclarationKind::Package)))
    {
        return Err((Unsupported, "Unsupported declaration suffix"));
    }
    Ok(Declaration {
        kind,
        name: name.to_owned(),
        alias,
        stereotypes,
        opens_container,
    })
}

fn name_token(input: &str) -> Result<(&str, &str), ()> {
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

fn relation(line: &str) -> Result<Option<Arrow>, Failure> {
    let Ok((left, tail)) = name_token(line) else {
        return Ok(None);
    };
    let Some((token, tail)) = arrow_token(tail) else {
        return Ok(None);
    };
    let (heads, visibility, direction) =
        arrow_modifiers(token).ok_or((Unsupported, "Unsupported arrow form or modifier"))?;
    let right_bracketed = tail.starts_with('[');
    let (right, tail) = name_token(tail).map_err(|_| {
        if tail.is_empty() {
            (Syntax, "Expected an arrow endpoint")
        } else {
            (Unsupported, "Unsupported arrow endpoint")
        }
    })?;
    let label = if tail.is_empty() {
        None
    } else if let Some(label) = tail.strip_prefix(':') {
        Some(label.trim().to_owned())
    } else {
        return Err((Unsupported, "Unsupported arrow suffix"));
    };
    Ok(Some(Arrow {
        left: Endpoint {
            name: left.to_owned(),
            bracketed: line.starts_with('['),
        },
        right: Endpoint {
            name: right.to_owned(),
            bracketed: right_bracketed,
        },
        token: token.to_owned(),
        heads,
        visibility,
        direction,
        label,
    }))
}

fn arrow_token(input: &str) -> Option<(&str, &str)> {
    let body = input.strip_prefix('<').unwrap_or(input);
    let mut tail = body.trim_start_matches(['-', '.']);
    if body.len() == tail.len() {
        return None;
    }
    loop {
        if let Some(after) = tail.strip_prefix('[').and_then(|s| s.split_once(']')) {
            let suffix = after.1;
            if suffix.starts_with(['-', '.', '>'])
                || suffix.find('-').is_some_and(|end| {
                    end > 0 && suffix[..end].chars().all(|ch| ch.is_ascii_alphabetic())
                })
            {
                tail = suffix;
                continue;
            }
        }
        let after_letters = tail.trim_start_matches(|ch: char| ch.is_ascii_alphabetic());
        if after_letters.starts_with(['-', '.']) {
            tail = after_letters.trim_start_matches(['-', '.']);
        } else {
            break;
        }
    }
    tail = tail.strip_prefix('>').unwrap_or(tail);
    let end = input.len() - tail.len();
    Some((&input[..end], tail.trim_start()))
}

fn arrow_modifiers(token: &str) -> Option<(ArrowHeads, Visibility, Option<DirectionHint>)> {
    let left = token.starts_with('<');
    let right = token.ends_with('>');
    let heads = match (left, right) {
        (true, true) => ArrowHeads::Both,
        (true, false) => ArrowHeads::Left,
        (false, true) => ArrowHeads::Right,
        (false, false) => ArrowHeads::None,
    };
    let mut body = token.trim_start_matches('<').trim_end_matches('>');
    let mut visibility = Visibility::Visible;
    let mut direction = None;
    while !body.is_empty() {
        let rest = body.trim_start_matches(['-', '.']);
        if rest.len() != body.len() {
            body = rest;
        } else if let Some(rest) = body
            .strip_prefix("[hidden]")
            .filter(|_| visibility == Visibility::Visible)
        {
            visibility = Visibility::Hidden;
            body = rest;
        } else if direction.is_none() {
            let end = body
                .find(|ch: char| !ch.is_ascii_alphabetic())
                .unwrap_or(body.len());
            direction = Some(match &body[..end] {
                "left" | "l" => DirectionHint::Left,
                "right" | "r" => DirectionHint::Right,
                "up" | "u" => DirectionHint::Up,
                "down" | "d" => DirectionHint::Down,
                _ => return None,
            });
            body = &body[end..];
        } else {
            return None;
        }
    }
    Some((heads, visibility, direction))
}

fn brace_delta(line: &str) -> i32 {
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

fn style_line(line: &str, selectors: &mut Vec<String>) -> Result<NodeKind, Failure> {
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
        .split_once(char::is_whitespace)
        .ok_or((Syntax, "Expected a style property and value"))?;
    if selectors.is_empty() || value.contains(['{', '}']) {
        return Err((Unsupported, "Unsupported style rule"));
    }
    Ok(NodeKind::StyleProperty {
        selectors: selectors.clone(),
        name: name.to_owned(),
        value: value.trim().to_owned(),
    })
}
