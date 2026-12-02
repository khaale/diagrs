mod lower;

use diagrs_core::{inspection, Diagnostic, DiagnosticKind, ExpansionSpan, Origin};
use diagrs_structural::uml::class::{Spot, Visibility};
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
    Entity,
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
            Self::Class | Self::AbstractClass | Self::Interface | Self::Enum | Self::Entity => {
                "class"
            }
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
        #[serde(
            skip_serializing_if = "Option::is_none",
            serialize_with = "serialize_spot"
        )]
        spot: Option<Spot>,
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
        #[serde(skip_serializing_if = "is_false")]
        is_static: bool,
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
        #[serde(skip_serializing_if = "is_false")]
        is_static: bool,
        #[serde(skip_serializing_if = "is_false")]
        is_abstract: bool,
    },
    EntityField {
        name: String,
        type_name: Option<String>,
        required: bool,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        stereotypes: Vec<String>,
    },
    Separator,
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
        left_multiplicity: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        right_multiplicity: Option<String>,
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

fn is_false(value: &bool) -> bool {
    !value
}

fn serialize_spot<S: Serializer>(spot: &Option<Spot>, serializer: S) -> Result<S::Ok, S::Error> {
    spot.as_ref()
        .map(|spot| serde_json::json!({"letter": spot.letter, "color": spot.color}))
        .serialize(serializer)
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
    if !matches!(
        word,
        "class" | "enum" | "entity" | "object" | "usecase" | "node" | "artifact"
    ) {
        return class_relation_evidence(line).then_some(DiagramKind::Class);
    }
    let (_, tail) = name_token(rest).ok()?;
    // A keyword can also be the left endpoint of an ordinary arrow.
    if tail.starts_with(['-', '.', '<', '>']) && !tail.starts_with("<<") {
        return None;
    }
    match word {
        "class" | "enum" => Some(DiagramKind::Class),
        "entity"
            if matches!(
                declaration(DiagramKind::Class, line),
                Some(Command::Declaration { .. })
            ) && (line.ends_with('{') || line.ends_with("{}")) =>
        {
            Some(DiagramKind::Class)
        }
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
                | DeclarationKind::Enum
                | DeclarationKind::Entity,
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
            Some(DeclarationKind::Entity) => entity_field(line),
            Some(DeclarationKind::Enum) => identifier(line).map(|name| Command::EnumLiteral {
                name: name.to_owned(),
            }),
            Some(DeclarationKind::Object) => field(line),
            _ if crate::ast::shared::together(line) => {
                self.bodies.push(None);
                return NodeKind::StructuralUml(Command::Together);
            }
            _ => declaration(family, line).or_else(|| relation(family, line)),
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
        (DiagramKind::Class, "entity") => Entity,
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
    let (mut stereotypes, color, tail) = crate::styles::declaration_adornments(tail)?;
    let spot_spec = stereotypes.first().and_then(|role| {
        let (spot, role) = role.strip_prefix('(')?.split_once(')')?;
        let (letter, color) = spot.split_once(',')?;
        Some((letter, color, role))
    });
    let spot = if let Some((letter, color, role)) =
        spot_spec.filter(|_| matches!(kind, Class | AbstractClass | Interface | Enum | Entity))
    {
        let mut chars = letter.trim().chars();
        let letter = chars.next()?;
        if chars.next().is_some() {
            return None;
        }
        let spot = Spot {
            letter,
            color: crate::styles::rgb(color.trim())?,
        };
        if role.trim().is_empty() {
            stereotypes.remove(0);
        } else {
            stereotypes[0] = role.trim().to_owned();
        }
        Some(spot)
    } else {
        None
    };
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
                    Class
                        | AbstractClass
                        | Interface
                        | Enum
                        | Entity
                        | Object
                        | Boundary
                        | Node
                        | Package
                )
            || tail == "{}"
                && matches!(
                    kind,
                    Class | AbstractClass | Interface | Enum | Entity | Package
                ))
    {
        return None;
    }
    Some(Command::Declaration {
        declaration_kind: kind,
        name: name.to_owned(),
        alias,
        stereotypes,
        color,
        spot,
        opens_body,
    })
}

fn member(mut line: &str, parameter_origin: impl Fn(&str) -> Origin) -> Option<Command> {
    let mut is_static = false;
    let mut is_abstract = false;
    let mut visibility = None;
    loop {
        if let Some(rest) = line
            .strip_prefix("{static}")
            .or_else(|| line.strip_prefix("{classifier}"))
        {
            is_static = true;
            line = rest.trim_start();
        } else if let Some(rest) = line.strip_prefix("{abstract}") {
            is_abstract = true;
            line = rest.trim_start();
        } else if visibility.is_none() {
            visibility = match line.chars().next()? {
                '+' => Some(Visibility::Public),
                '-' => Some(Visibility::Private),
                '#' => Some(Visibility::Protected),
                '~' => Some(Visibility::Package),
                _ => None,
            };
            if visibility.is_none() {
                break;
            }
            line = line[1..].trim_start();
        } else {
            break;
        }
    }

    if let Some((head, signature)) = line.split_once('(') {
        let (name, prefix_type) = typed_name(head.trim())?;
        let (arguments, result) = signature.split_once(')')?;
        let mut parameters = Vec::new();
        let mut arguments = arguments.trim();
        while !arguments.is_empty() {
            let end = top_level_comma(arguments).unwrap_or(arguments.len());
            let parameter = arguments[..end].trim();
            let (name, type_name) = typed_name(parameter)?;
            parameters.push(Parameter {
                name: name.to_owned(),
                type_name: type_name?.to_owned(),
                origin: parameter_origin(parameter),
            });
            if end == arguments.len() {
                break;
            }
            arguments = arguments[end + 1..].trim_start();
            if arguments.is_empty() {
                return None;
            }
        }
        let result = result.trim();
        let type_name = match (prefix_type, result.is_empty()) {
            (ty, true) => ty,
            (None, false) => Some(member_type(result.strip_prefix(':')?.trim())?),
            (Some(_), false) => return None,
        };
        Some(Command::Operation {
            name: name.to_owned(),
            type_name: type_name.map(str::to_owned),
            visibility,
            parameters,
            is_static,
            is_abstract,
        })
    } else if !is_abstract {
        let (name, type_name) = typed_name(line)?;
        Some(Command::Attribute {
            name: name.to_owned(),
            type_name: type_name.map(str::to_owned),
            visibility,
            is_static,
        })
    } else {
        None
    }
}

fn identifier(text: &str) -> Option<&str> {
    if text.starts_with(['"', '[']) {
        return None;
    }
    let (name, rest) = name_token(text).ok()?;
    rest.is_empty().then_some(name)
}

/// Accept the two common type positions while retaining the complete type spelling.
fn typed_name(text: &str) -> Option<(&str, Option<&str>)> {
    if let Some(name) = identifier(text) {
        return Some((name, None));
    }
    if !text.starts_with(['"', '[']) {
        if let Ok((name, suffix)) = name_token(text) {
            if let Some(ty) = suffix.strip_prefix(':').filter(|ty| !ty.starts_with(':')) {
                return Some((name, Some(member_type(ty.trim())?)));
            }
        }
    }
    let (ty, name) = text.rsplit_once(char::is_whitespace)?;
    Some((identifier(name)?, Some(member_type(ty.trim_end())?)))
}

fn member_type(text: &str) -> Option<&str> {
    let mut pending = Vec::new();
    if !text.chars().next()?.is_alphanumeric() && !text.starts_with(['_', '?']) {
        return None;
    }
    for ch in text.chars() {
        match ch {
            '<' => pending.push('>'),
            '[' => pending.push(']'),
            '>' | ']' if pending.pop() != Some(ch) => return None,
            '>' | ']' => {}
            ',' if pending.last() == Some(&'>') => {}
            '.' | '_' | '?' | ':' | '&' => {}
            ch if ch.is_alphanumeric() || ch.is_whitespace() => {}
            _ => return None,
        }
    }
    pending.is_empty().then_some(text)
}

fn top_level_comma(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (index, ch) in text.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => return Some(index),
            _ => {}
        }
    }
    None
}

fn entity_field(line: &str) -> Option<Command> {
    if line == "--" {
        return Some(Command::Separator);
    }
    let required = line.starts_with('*');
    let line = line.strip_prefix('*').unwrap_or(line).trim_start();
    let adornments = line.find("<<");
    let (field, tail) = adornments.map_or((line, ""), |index| line.split_at(index));
    let (stereotypes, color, rest) = crate::styles::declaration_adornments(tail)?;
    if color.is_some() || !rest.is_empty() {
        return None;
    }
    let (name, type_name) = match field.trim().split_once(':') {
        Some((name, ty)) if !ty.trim().is_empty() => {
            (identifier(name.trim())?, Some(ty.trim().to_owned()))
        }
        Some(_) => return None,
        None => (identifier(field.trim())?, None),
    };
    Some(Command::EntityField {
        name: name.to_owned(),
        type_name,
        required,
        stereotypes,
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

fn class_relation_evidence(line: &str) -> bool {
    let Some(Command::Relation {
        arrow,
        left_multiplicity,
        right_multiplicity,
        ..
    }) = relation(DiagramKind::Class, line)
    else {
        return false;
    };
    let has_multiplicity = left_multiplicity.is_some() || right_multiplicity.is_some();
    let has_decoration =
        arrow.starts_with(['*', 'o', '|', '}']) || arrow.ends_with(['*', 'o', '|', '{']);
    // Sequence circle arrows can have the same outer token. Require a
    // supported Class interpretation before this line establishes the family.
    (has_multiplicity || has_decoration) && lower::class_relation_evidence(&arrow, has_multiplicity)
}

fn relation(family: DiagramKind, line: &str) -> Option<Command> {
    let (left, tail) = name_token(line).ok()?;
    let (left_multiplicity, tail) = if family == DiagramKind::Class {
        multiplicity(tail)?
    } else {
        (None, tail)
    };
    let (arrow, tail) = if family == DiagramKind::Class {
        crate::styles::connector::class_token(tail)
    } else {
        crate::styles::connector::directional_token(tail)
    };
    let (right_multiplicity, tail) = if family == DiagramKind::Class {
        // A quoted right name and a quoted multiplicity share a delimiter.
        // Consume an adornment only if an endpoint token can follow it.
        let (label, rest) = multiplicity(tail)?;
        if label.is_some() && name_token(rest).is_ok() {
            (label, rest)
        } else {
            (None, tail)
        }
    } else {
        (None, tail)
    };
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
        left_multiplicity,
        right_multiplicity,
        color: color.map(str::to_owned),
        label,
    })
}

fn multiplicity(tail: &str) -> Option<(Option<String>, &str)> {
    if tail.starts_with('"') {
        let (text, rest) = name_token(tail).ok()?;
        Some((Some(text.to_owned()), rest))
    } else {
        Some((None, tail))
    }
}
