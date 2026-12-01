mod lower;

use diagrs_core::{Diagnostic, DiagnosticKind, Origin};
use serde::Serialize;

use crate::ast::{brace_delta, name_token, DiagramKind, NodeKind};

pub(crate) use lower::lower;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationKind {
    Class,
    Interface,
    Object,
    Actor,
    UseCase,
    Boundary,
    Node,
    Artifact,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    Declaration {
        declaration_kind: DeclarationKind,
        name: String,
        alias: Option<String>,
        opens_body: bool,
    },
    Attribute {
        name: String,
        type_name: Option<String>,
    },
    Operation {
        name: String,
        type_name: Option<String>,
    },
    Field {
        name: String,
        value: String,
    },
    Relation {
        left: String,
        right: String,
        arrow: String,
        label: Option<String>,
    },
    CloseBody,
}

pub(crate) fn recognizes(family: DiagramKind) -> bool {
    matches!(
        family,
        DiagramKind::Class | DiagramKind::Object | DiagramKind::UseCase | DiagramKind::Deployment
    )
}

pub(crate) fn evidence(line: &str) -> Option<DiagramKind> {
    let (word, rest) = words(line);
    let (_, tail) = name_token(rest).ok()?;
    // A keyword can also be the left endpoint of an ordinary arrow.
    if tail.starts_with(['-', '.', '<', '>']) {
        return None;
    }
    match word {
        "class" | "enum" => Some(DiagramKind::Class),
        "object" => Some(DiagramKind::Object),
        "usecase" => Some(DiagramKind::UseCase),
        "node" | "artifact" => Some(DiagramKind::Deployment),
        _ => None,
    }
}

fn words(line: &str) -> (&str, &str) {
    let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    (word, rest.trim_start())
}

#[derive(Default)]
pub(crate) struct Parser {
    bodies: Vec<DeclarationKind>,
    opaque_depth: i32,
}

impl Parser {
    pub(crate) fn parse(&mut self, family: DiagramKind, line: &str, origin: &Origin) -> NodeKind {
        let diagnostic = |kind, message| NodeKind::Recovery {
            diagnostic: Diagnostic::located(kind, message, origin.location().clone()),
        };
        if self.opaque_depth > 0 {
            self.opaque_depth += brace_delta(line);
            return diagnostic(
                DiagnosticKind::Unsupported,
                "Content of an unsupported UML body",
            );
        }
        if line == "}" {
            return if self.bodies.pop().is_some() {
                NodeKind::StructuralUml(Command::CloseBody)
            } else {
                diagnostic(DiagnosticKind::Syntax, "Unexpected UML closing brace")
            };
        }
        let command = match self.bodies.last() {
            Some(DeclarationKind::Class | DeclarationKind::Interface) => member(line),
            Some(DeclarationKind::Object) => field(line),
            _ => declaration(family, line).or_else(|| relation(line)),
        };
        if let Some(command) = command {
            if let Command::Declaration {
                declaration_kind,
                opens_body: true,
                ..
            } = command
            {
                self.bodies.push(declaration_kind);
            }
            return NodeKind::StructuralUml(command);
        }
        self.opaque_depth = brace_delta(line).max(0);
        diagnostic(
            DiagnosticKind::Unsupported,
            "Command is outside the structural UML subset",
        )
    }
}

fn declaration(family: DiagramKind, line: &str) -> Option<Command> {
    use DeclarationKind::*;
    let (word, rest) = words(line);
    let kind = match (family, word) {
        (DiagramKind::Class, "class") => Class,
        (DiagramKind::Class, "interface") => Interface,
        (DiagramKind::Object, "object") => Object,
        (DiagramKind::UseCase, "actor") => Actor,
        (DiagramKind::UseCase, "usecase") => UseCase,
        (DiagramKind::UseCase, "rectangle") => Boundary,
        (DiagramKind::Deployment, "node") => Node,
        (DiagramKind::Deployment, "artifact") => Artifact,
        _ => return None,
    };
    let (mut name, mut tail) = name_token(rest).ok()?;
    let mut alias = None;
    if let ("as", rhs) = words(tail) {
        let quoted_name = rest.starts_with('"');
        let quoted_rhs = rhs.starts_with('"');
        // Classifier and object aliases require one delimited display name.
        if rhs.starts_with('[')
            || (matches!(kind, Class | Interface | Object) && !(quoted_name || quoted_rhs))
        {
            return None;
        }
        let (second, after_alias) = name_token(rhs).ok()?;
        if quoted_rhs {
            if quoted_name {
                return None;
            }
            alias = Some(name.to_owned());
            name = second;
        } else {
            alias = Some(second.to_owned());
        }
        tail = after_alias;
    }
    let opens_body = tail == "{";
    if rest.starts_with('[')
        || kind == Boundary && !opens_body
        || !(tail.is_empty()
            || opens_body && matches!(kind, Class | Interface | Object | Boundary | Node))
    {
        return None;
    }
    Some(Command::Declaration {
        declaration_kind: kind,
        name: name.to_owned(),
        alias,
        opens_body,
    })
}

fn member(line: &str) -> Option<Command> {
    let (name, tail) = name_token(line).ok()?;
    if line.starts_with(['"', '[']) {
        return None;
    }
    let (operation, tail) = tail
        .strip_prefix("()")
        .map_or((false, tail), |rest| (true, rest.trim_start()));
    let type_name = if tail.is_empty() {
        None
    } else {
        let ty = tail.strip_prefix(':')?.trim();
        let (_, rest) = name_token(ty).ok()?;
        if !rest.is_empty() || ty.starts_with(['"', '[']) {
            return None;
        }
        Some(ty.to_owned())
    };
    if operation {
        Some(Command::Operation {
            name: name.to_owned(),
            type_name,
        })
    } else {
        Some(Command::Attribute {
            name: name.to_owned(),
            type_name,
        })
    }
}

fn field(line: &str) -> Option<Command> {
    let (name, tail) = name_token(line).ok()?;
    if line.starts_with(['"', '[']) {
        return None;
    }
    Some(Command::Field {
        name: name.to_owned(),
        value: tail.strip_prefix('=')?.trim().to_owned(),
    })
}

fn relation(line: &str) -> Option<Command> {
    let (left, tail) = name_token(line).ok()?;
    let arrow_end = tail
        .find(|ch: char| !matches!(ch, '<' | '>' | '|' | '-' | '.'))
        .unwrap_or(tail.len());
    let arrow = &tail[..arrow_end];
    let (right, suffix) = name_token(tail[arrow_end..].trim_start()).ok()?;
    let label = if suffix.is_empty() {
        None
    } else {
        Some(suffix.strip_prefix(':')?.trim().to_owned())
    };
    if line.starts_with('[') || tail[arrow_end..].trim_start().starts_with('[') || arrow.is_empty()
    {
        return None;
    }
    Some(Command::Relation {
        left: left.to_owned(),
        right: right.to_owned(),
        arrow: arrow.to_owned(),
        label,
    })
}
