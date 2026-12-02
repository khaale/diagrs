mod lower;

use diagrs_core::{inspection, Diagnostic, DiagnosticKind, ExpansionSpan, Origin};
use diagrs_structural::uml::class::Visibility;
use serde::{Serialize, Serializer};

use crate::ast::{brace_delta, name_token, DiagramKind, NodeKind};
use crate::ExpandedBlock;

pub(crate) use lower::lower;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationKind {
    Class,
    AbstractClass,
    Interface,
    Enum,
    Package,
    Object,
    Actor,
    UseCase,
    Boundary,
    Node,
    Artifact,
}

impl DeclarationKind {
    fn style_role(self) -> &'static str {
        match self {
            Self::Class | Self::AbstractClass | Self::Interface | Self::Enum => "class",
            Self::Package => "package",
            Self::Object => "object",
            Self::Actor => "actor",
            Self::UseCase => "usecase",
            Self::Boundary => "rectangle",
            Self::Node => "node",
            Self::Artifact => "artifact",
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    Declaration {
        declaration_kind: DeclarationKind,
        name: String,
        alias: Option<String>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        stereotypes: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        opens_body: bool,
    },
    Attribute {
        name: String,
        type_name: Option<String>,
        #[serde(
            skip_serializing_if = "Option::is_none",
            serialize_with = "serialize_visibility"
        )]
        visibility: Option<Visibility>,
    },
    Operation {
        name: String,
        type_name: Option<String>,
        #[serde(
            skip_serializing_if = "Option::is_none",
            serialize_with = "serialize_visibility"
        )]
        visibility: Option<Visibility>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        parameters: Vec<Parameter>,
    },
    EnumLiteral {
        name: String,
    },
    Field {
        name: String,
        value: String,
    },
    Relation {
        left: String,
        right: String,
        arrow: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        label: Option<String>,
    },
    CloseBody,
    Together,
    EndTogether,
}

#[derive(Debug, Serialize)]
pub struct Parameter {
    pub name: String,
    pub type_name: String,
    #[serde(serialize_with = "serialize_origin")]
    pub origin: Origin,
}

fn serialize_origin<S: Serializer>(origin: &Origin, serializer: S) -> Result<S::Ok, S::Error> {
    inspection::origin(origin).serialize(serializer)
}

fn serialize_visibility<S: Serializer>(
    visibility: &Option<Visibility>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    visibility.map(Visibility::as_str).serialize(serializer)
}

pub(crate) fn recognizes(family: DiagramKind) -> bool {
    matches!(
        family,
        DiagramKind::Class | DiagramKind::Object | DiagramKind::UseCase | DiagramKind::Deployment
    )
}

pub(crate) fn evidence(line: &str) -> Option<DiagramKind> {
    let (word, rest) = words(line);
    if word == "abstract" && words(rest).0 == "class" {
        return evidence(rest);
    }
    let (_, tail) = name_token(rest).ok()?;
    // A keyword can also be the left endpoint of an ordinary arrow.
    if tail.starts_with(['-', '.', '<', '>']) && !tail.starts_with("<<") {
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

pub(crate) fn opens_class_body(line: &str) -> bool {
    matches!(
        declaration(DiagramKind::Class, line),
        Some(Command::Declaration {
            declaration_kind: DeclarationKind::Class
                | DeclarationKind::AbstractClass
                | DeclarationKind::Interface
                | DeclarationKind::Enum,
            opens_body: true,
            ..
        })
    )
}

pub(crate) fn class_body_delta(line: &str) -> i32 {
    if line == "}" {
        -1
    } else if line.ends_with('{') {
        brace_delta(line).max(0)
    } else {
        0
    }
}

fn words(line: &str) -> (&str, &str) {
    let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    (word, rest.trim_start())
}

#[derive(Default)]
pub(crate) struct Parser {
    bodies: Vec<Option<DeclarationKind>>,
    opaque_depth: i32,
}

impl Parser {
    pub(crate) fn parse(
        &mut self,
        family: DiagramKind,
        expanded: &ExpandedBlock,
        span: &ExpansionSpan,
    ) -> NodeKind {
        let line = expanded.text().slice(span).unwrap();
        let origin = expanded.origin(span).unwrap();
        let diagnostic = |kind, message| NodeKind::Recovery {
            diagnostic: Diagnostic::located(kind, message, origin.location().clone()),
        };
        let body_delta = || {
            if family == DiagramKind::Class && !self.bodies.is_empty() {
                class_body_delta(line)
            } else {
                brace_delta(line)
            }
        };
        if self.opaque_depth > 0 {
            self.opaque_depth += body_delta();
            return diagnostic(
                DiagnosticKind::Unsupported,
                "Content of an unsupported UML body",
            );
        }
        if line == "}" {
            return match self.bodies.pop() {
                Some(Some(_)) => NodeKind::StructuralUml(Command::CloseBody),
                Some(None) => NodeKind::StructuralUml(Command::EndTogether),
                None => diagnostic(DiagnosticKind::Syntax, "Unexpected UML closing brace"),
            };
        }
        let command = match self.bodies.last().copied().flatten() {
            Some(
                DeclarationKind::Class
                | DeclarationKind::AbstractClass
                | DeclarationKind::Interface,
            ) => {
                let subcommand_origin = expanded.subcommand_origins(span);
                member(line, |parameter| {
                    // The parameter is a subslice of the expanded command.
                    let start = parameter.as_ptr() as usize - line.as_ptr() as usize;
                    subcommand_origin(start..start + parameter.len())
                })
            }
            Some(DeclarationKind::Enum) => identifier(line).map(|name| Command::EnumLiteral {
                name: name.to_owned(),
            }),
            Some(DeclarationKind::Object) => field(line),
            _ if crate::ast::shared::together(line) => {
                self.bodies.push(None);
                return NodeKind::StructuralUml(Command::Together);
            }
            _ => declaration(family, line).or_else(|| relation(line)),
        };
        if let Some(command) = command {
            if let Command::Declaration {
                declaration_kind,
                opens_body: true,
                ..
            } = command
            {
                self.bodies.push(Some(declaration_kind));
            }
            return NodeKind::StructuralUml(command);
        }
        self.opaque_depth = body_delta().max(0);
        diagnostic(
            DiagnosticKind::Unsupported,
            "Command is outside the structural UML subset",
        )
    }
}

fn declaration(family: DiagramKind, line: &str) -> Option<Command> {
    use DeclarationKind::*;
    let (word, mut rest) = words(line);
    let kind = match (family, word) {
        (DiagramKind::Class, "class") => Class,
        (DiagramKind::Class, "abstract") if words(rest).0 == "class" => {
            rest = words(rest).1;
            AbstractClass
        }
        (DiagramKind::Class, "interface") => Interface,
        (DiagramKind::Class, "enum") => Enum,
        (DiagramKind::Class, "package") => Package,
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
            || (matches!(kind, Class | AbstractClass | Interface | Enum | Object)
                && !(quoted_name || quoted_rhs))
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
    let (stereotypes, color, tail) = crate::styles::declaration_adornments(tail)?;
    if kind == Object
        && color
            .as_ref()
            .is_some_and(|color| color.contains([':', ';']))
    {
        return None;
    }
    let opens_body = tail == "{";
    if rest.starts_with('[')
        || (kind == Boundary && !opens_body || kind == Package && !opens_body && tail != "{}")
        || !(tail.is_empty()
            || opens_body
                && matches!(
                    kind,
                    Class | AbstractClass | Interface | Enum | Object | Boundary | Node | Package
                )
            || tail == "{}" && matches!(kind, AbstractClass | Enum | Package))
    {
        return None;
    }
    Some(Command::Declaration {
        declaration_kind: kind,
        name: name.to_owned(),
        alias,
        stereotypes,
        color,
        opens_body,
    })
}

fn member(line: &str, parameter_origin: impl Fn(&str) -> Origin) -> Option<Command> {
    let visibility = match line.chars().next()? {
        '+' => Some(Visibility::Public),
        '-' => Some(Visibility::Private),
        '#' => Some(Visibility::Protected),
        '~' => Some(Visibility::Package),
        _ => None,
    };
    let line = visibility.map_or(line, |_| line[1..].trim_start());
    let (name, tail) = name_token(line).ok()?;
    if line.starts_with(['"', '[']) {
        return None;
    }
    if let Some(signature) = tail.strip_prefix('(') {
        let (parameters, result) = signature.split_once(')')?;
        let parameters = parameters.trim();
        let parameters = if parameters.is_empty() {
            Vec::new()
        } else {
            parameters
                .split(',')
                .map(|parameter| parse_parameter(parameter.trim(), &parameter_origin))
                .collect::<Option<_>>()?
        };
        Some(Command::Operation {
            name: name.to_owned(),
            type_name: optional_type(result.trim_start())?,
            visibility,
            parameters,
        })
    } else {
        Some(Command::Attribute {
            name: name.to_owned(),
            type_name: optional_type(tail)?,
            visibility,
        })
    }
}

fn identifier(text: &str) -> Option<&str> {
    if text.starts_with(['"', '[']) {
        return None;
    }
    let (name, rest) = name_token(text).ok()?;
    rest.is_empty().then_some(name)
}

fn optional_type(suffix: &str) -> Option<Option<String>> {
    if suffix.is_empty() {
        return Some(None);
    }
    Some(Some(
        identifier(suffix.strip_prefix(':')?.trim())?.to_owned(),
    ))
}

fn parse_parameter(text: &str, origin: impl Fn(&str) -> Origin) -> Option<Parameter> {
    let (name, type_name) = match text.split_once(':') {
        Some((name, ty)) => (identifier(name.trim())?, identifier(ty.trim())?),
        None => {
            let (ty, name) = text.split_once(char::is_whitespace)?;
            (identifier(name.trim())?, identifier(ty)?)
        }
    };
    Some(Parameter {
        name: name.to_owned(),
        type_name: type_name.to_owned(),
        origin: origin(text),
    })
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
    let (arrow, tail) = crate::styles::connector::directional_token(tail);
    let (right, suffix) = name_token(tail).ok()?;
    let (color, suffix) = crate::styles::connector::split_suffix(suffix);
    let label = if suffix.is_empty() {
        None
    } else {
        Some(suffix.strip_prefix(':')?.trim().to_owned())
    };
    if line.starts_with('[') || tail.starts_with('[') || arrow.is_empty() {
        return None;
    }
    Some(Command::Relation {
        left: left.to_owned(),
        right: right.to_owned(),
        arrow: arrow.to_owned(),
        color: color.map(str::to_owned),
        label,
    })
}
