mod lower;

use diagrs_core::{inspection, Diagnostic, DiagnosticKind, ExpansionSpan, Origin};
use diagrs_structural::uml::class::{SectionRule, Spot, Visibility};
use serde::{Serialize, Serializer};

use crate::ast::{brace_delta, name_token, DiagramKind, NodeKind};
use crate::ExpandedBlock;

pub(crate) use lower::lower;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationKind {
    Class,
    Component,
    AbstractClass,
    Interface,
    Enum,
    Entity,
    Map,
    Package,
    Database,
    Object,
    Rectangle,
    Queue,
    State,
    Agent,
    Action,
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
            Self::Component => "component",
            Self::Map => "map",
            Self::Package => "package",
            Self::Database => "database",
            Self::Object => "object",
            Self::Rectangle => "rectangle",
            Self::Queue => "queue",
            Self::State => "state",
            Self::Agent => "agent",
            Self::Action => "action",
            Self::Actor => "actor",
            Self::UseCase => "usecase",
            Self::Boundary => "rectangle",
            Self::Node => "node",
            Self::Artifact => "artifact",
        }
    }

    fn package_shape(self) -> Option<diagrs_core::PackageShape> {
        use diagrs_core::PackageShape;
        match self {
            Self::Database => Some(PackageShape::Database),
            Self::Node => Some(PackageShape::Node),
            Self::Rectangle | Self::Component => Some(PackageShape::Rectangle),
            _ => None,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    AllowMixing,
    Declaration {
        declaration_kind: DeclarationKind,
        name: String,
        alias: Option<String>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        stereotypes: Vec<String>,
        // Class method selectors compare the authored interior of a stereotype.
        #[serde(skip)]
        method_stereotypes: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        #[serde(
            skip_serializing_if = "Option::is_none",
            serialize_with = "serialize_spot"
        )]
        spot: Option<Spot>,
        opens_body: bool,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        inheritance: Vec<Parent>,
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
        #[serde(
            skip_serializing_if = "Option::is_none",
            serialize_with = "serialize_visibility"
        )]
        visibility: Option<Visibility>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        stereotypes: Vec<String>,
    },
    Separator {
        #[serde(
            skip_serializing_if = "Option::is_none",
            serialize_with = "serialize_rule"
        )]
        rule: Option<SectionRule>,
        #[serde(skip_serializing_if = "String::is_empty")]
        caption: String,
    },
    TextRow {
        text: String,
    },
    EnumLiteral {
        name: String,
    },
    Field {
        name: String,
        value: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    MapEntry {
        key: String,
        value: String,
    },
    Relation {
        left: String,
        right: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        left_member: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        right_member: Option<String>,
        #[serde(skip)]
        right_member_label: Option<String>,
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
pub struct Parent {
    pub name: String,
    pub implements: bool,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_optional_origin"
    )]
    pub origin: Option<Origin>,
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

fn serialize_rule<S: Serializer>(
    rule: &Option<SectionRule>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    rule.map(SectionRule::as_str).serialize(serializer)
}

fn serialize_spot<S: Serializer>(spot: &Option<Spot>, serializer: S) -> Result<S::Ok, S::Error> {
    spot.as_ref()
        .map(|spot| serde_json::json!({"letter": spot.letter, "color": spot.color}))
        .serialize(serializer)
}

fn serialize_optional_origin<S: Serializer>(
    origin: &Option<Origin>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    origin
        .as_ref()
        .map(inspection::origin)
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
    if word.eq_ignore_ascii_case("abstract") {
        if words(rest).0.eq_ignore_ascii_case("class") {
            return evidence(rest);
        }
        return declaration(DiagramKind::Class, line, |_| None).map(|_| DiagramKind::Class);
    }
    let lower;
    let word = if word.eq_ignore_ascii_case("class")
        || word.eq_ignore_ascii_case("interface")
        || word.eq_ignore_ascii_case("enum")
        || word.eq_ignore_ascii_case("entity")
        || word.eq_ignore_ascii_case("object")
    {
        lower = word.to_ascii_lowercase();
        lower.as_str()
    } else {
        word
    };
    if !matches!(
        word,
        "class"
            | "interface"
            | "enum"
            | "entity"
            | "object"
            | "usecase"
            | "node"
            | "artifact"
            | "map"
    ) {
        return None;
    }
    let (_, tail) = name_token(rest).ok()?;
    // A keyword can also be the left endpoint of an ordinary arrow.
    if tail.starts_with(['-', '.', '<', '>']) && !tail.starts_with("<<") {
        return None;
    }
    match word {
        "class" | "enum" => Some(DiagramKind::Class),
        "map" if opens_map(line) => Some(DiagramKind::Class),
        "interface"
            if matches!(
                declaration(DiagramKind::Class, line, |_| None),
                Some(Command::Declaration { inheritance, .. }) if !inheritance.is_empty()
            ) =>
        {
            Some(DiagramKind::Class)
        }
        "entity"
            if matches!(
                declaration(DiagramKind::Class, line, |_| None),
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

pub(crate) fn opens_member_body(line: &str) -> bool {
    [DiagramKind::Class, DiagramKind::Object]
        .into_iter()
        .any(|family| {
            matches!(
                declaration(family, line, |_| None),
                Some(Command::Declaration {
                    declaration_kind: DeclarationKind::Class
                        | DeclarationKind::AbstractClass
                        | DeclarationKind::Interface
                        | DeclarationKind::Enum
                        | DeclarationKind::Entity
                        | DeclarationKind::Map
                        | DeclarationKind::Object,
                    opens_body: true,
                    ..
                })
            )
        })
}

pub(crate) fn opens_package(line: &str) -> bool {
    let (word, _) = words(line);
    matches!(
        word.to_ascii_lowercase().as_str(),
        "package" | "database" | "node" | "rectangle" | "component"
    ) && matches!(
        declaration(DiagramKind::Class, line, |_| None),
        Some(Command::Declaration {
            opens_body: true,
            ..
        })
    )
}

pub(crate) fn opens_map(line: &str) -> bool {
    matches!(
        declaration(DiagramKind::Class, line, |_| None),
        Some(Command::Declaration {
            declaration_kind: DeclarationKind::Map,
            opens_body: true,
            ..
        })
    )
}

pub(crate) fn allow_mixing(line: &str) -> bool {
    line == "allowmixing"
}

pub(crate) fn class_presentation(kind: &NodeKind) -> bool {
    use crate::ast::shared::Command;
    matches!(
        kind,
        NodeKind::Shared(
            Command::Annotation {
                kind: diagrs_core::AnnotationKind::Legend | diagrs_core::AnnotationKind::Title,
                ..
            } | Command::SkinStart(_)
                | Command::SkinParam { .. }
        )
    )
}

fn class_body_delta(line: &str) -> i32 {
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
    allow_mixing: bool,
    class_maps: bool,
}

impl Parser {
    pub(crate) fn new(class_maps: bool) -> Self {
        Self {
            class_maps,
            ..Self::default()
        }
    }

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
            if matches!(family, DiagramKind::Class | DiagramKind::Object) && !self.bodies.is_empty()
            {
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
        let origin_of = |text: &str| {
            // Targets and parameters are subslices of the expanded command.
            let start = text.as_ptr() as usize - line.as_ptr() as usize;
            expanded.subcommand_origins(span)(start..start + text.len())
        };
        let command = match self.bodies.last().copied().flatten() {
            Some(
                DeclarationKind::Class
                | DeclarationKind::AbstractClass
                | DeclarationKind::Interface,
            ) => Some(
                section(line)
                    .or_else(|| member(line, origin_of))
                    .unwrap_or_else(|| Command::TextRow {
                        text: line.to_owned(),
                    }),
            ),
            Some(DeclarationKind::Entity) => Some(
                entity_field(line)
                    .or_else(|| {
                        member(line, origin_of).filter(|m| matches!(m, Command::Operation { .. }))
                    })
                    .unwrap_or_else(|| Command::TextRow {
                        text: line.to_owned(),
                    }),
            ),
            Some(DeclarationKind::Enum) => section(line).or_else(|| {
                Some(match identifier(line) {
                    Some(name) => Command::EnumLiteral {
                        name: name.to_owned(),
                    },
                    None => Command::TextRow {
                        text: line.to_owned(),
                    },
                })
            }),
            Some(DeclarationKind::Object) => Some(field(line)),
            Some(DeclarationKind::Map) => map_entry(line),
            _ if family == DiagramKind::Class && allow_mixing(line) => {
                self.allow_mixing = true;
                Some(Command::AllowMixing)
            }
            _ if crate::ast::shared::together(line) => {
                self.bodies.push(None);
                return NodeKind::StructuralUml(Command::Together);
            }
            _ => declaration(family, line, |name| Some(origin_of(name)))
                .filter(|command| family != DiagramKind::Class || self.permits(command))
                .or_else(|| {
                    (self.allow_mixing && words(line).0 == "component")
                        .then(|| mixed_component(line))
                        .flatten()
                })
                .or_else(|| relation(family, line, self.class_maps)),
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
        if self.bodies.last().copied().flatten() == Some(DeclarationKind::Map) {
            return diagnostic(
                DiagnosticKind::Syntax,
                "Expected a map entry with key => value",
            );
        }
        self.opaque_depth = body_delta().max(0);
        diagnostic(
            DiagnosticKind::Unsupported,
            "Command is outside the structural UML subset",
        )
    }

    fn permits(&self, command: &Command) -> bool {
        use DeclarationKind::*;
        match command {
            Command::Declaration {
                declaration_kind: Node | Rectangle | Database,
                opens_body,
                ..
            } => *opens_body || self.allow_mixing,
            Command::Declaration {
                declaration_kind: Queue | State | Agent | Action | Component,
                ..
            } => self.allow_mixing,
            _ => true,
        }
    }
}

fn declaration(
    family: DiagramKind,
    line: &str,
    parent_origin: impl Fn(&str) -> Option<Origin>,
) -> Option<Command> {
    use DeclarationKind::*;
    let (word, mut rest) = words(line);
    let lower;
    let word = if matches!(family, DiagramKind::Class | DiagramKind::Object) {
        lower = word.to_ascii_lowercase();
        lower.as_str()
    } else {
        word
    };
    let kind = match (family, word) {
        (DiagramKind::Class, "class") => Class,
        (DiagramKind::Class, "abstract") if words(rest).0.eq_ignore_ascii_case("class") => {
            rest = words(rest).1;
            AbstractClass
        }
        (DiagramKind::Class, "abstract") => AbstractClass,
        (DiagramKind::Class, "interface") => Interface,
        (DiagramKind::Class, "enum") => Enum,
        (DiagramKind::Class, "entity") => Entity,
        (DiagramKind::Class, "map") => Map,
        (DiagramKind::Class, "rectangle") => Rectangle,
        (DiagramKind::Class, "node") => Node,
        (DiagramKind::Class, "queue") => Queue,
        (DiagramKind::Class, "state") => State,
        (DiagramKind::Class, "agent") => Agent,
        (DiagramKind::Class, "action") => Action,
        (DiagramKind::Class, "component") => Component,
        (DiagramKind::Class, "database") => Database,
        (DiagramKind::Class | DiagramKind::Object, "package") => Package,
        (DiagramKind::Class | DiagramKind::Object, "object") => Object,
        (DiagramKind::UseCase, "actor") => Actor,
        (DiagramKind::UseCase, "usecase") => UseCase,
        (DiagramKind::UseCase, "rectangle") => Boundary,
        (DiagramKind::Deployment, "node") => Node,
        (DiagramKind::Deployment, "artifact") => Artifact,
        _ => return None,
    };
    let token = if kind == Package {
        package_name_token
    } else {
        name_token
    };
    let (mut name, mut tail) = token(rest).ok()?;
    let mut alias = None;
    if let ("as", rhs) = words(tail) {
        let quoted_name = rest.starts_with('"');
        let quoted_rhs = rhs.starts_with('"');
        // Classifier and object aliases require one delimited display name.
        if rhs.starts_with('[')
            || kind == Map && (!quoted_name || quoted_rhs)
            || (matches!(kind, Class | AbstractClass | Interface | Enum | Object)
                && !(quoted_name || quoted_rhs))
        {
            return None;
        }
        let (second, after_alias) = token(rhs).ok()?;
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
    let (inheritance, tail) = inheritance(kind, tail, parent_origin)?;
    // A Class enclosure or classifier can attach its opening brace to a color.
    let attached_body = family == DiagramKind::Class
        && tail
            .strip_suffix('{')
            .is_some_and(|head| head.contains('#'));
    let adornments = if attached_body {
        tail.strip_suffix('{')?.trim_end()
    } else {
        tail
    };
    let (mut stereotypes, color, tail) = crate::styles::declaration_adornments(adornments)?;
    let tail = if attached_body {
        if !tail.is_empty() {
            return None;
        }
        "{"
    } else {
        tail
    };
    let spot_spec = stereotypes.first().and_then(|role| {
        let (spot, role) = role.trim_start().strip_prefix('(')?.split_once(')')?;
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
            stereotypes[0] = role;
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
        || kind == Map && rest.starts_with('"') && alias.is_none()
        || (matches!(kind, Boundary | Map) && !opens_body
            || kind == Package && !opens_body && tail != "{}")
        || !(tail.is_empty()
            || opens_body
                && matches!(
                    kind,
                    Class
                        | AbstractClass
                        | Interface
                        | Enum
                        | Entity
                        | Map
                        | Object
                        | Boundary
                        | Node
                        | Rectangle
                        | Component
                        | Package
                        | Database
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
        method_stereotypes: if family == DiagramKind::Class {
            stereotypes.iter().map(|role| (*role).to_owned()).collect()
        } else {
            Vec::new()
        },
        stereotypes: stereotypes
            .into_iter()
            .map(|role| role.trim().to_owned())
            .collect(),
        color,
        spot,
        opens_body,
        inheritance,
    })
}

fn map_entry(line: &str) -> Option<Command> {
    let (key, value) = line.split_once("=>")?;
    let key = key.trim_end();
    if key.is_empty() {
        return None;
    }
    Some(Command::MapEntry {
        key: key.to_owned(),
        value: value.trim_start().to_owned(),
    })
}

fn package_name_token(input: &str) -> Result<(&str, &str), ()> {
    let (name, rest) = name_token(input)?;
    if input.starts_with(['"', '[']) {
        return Ok((name, rest));
    }
    let end = input[name.len()..]
        .find(|ch: char| !(ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.')))
        .map_or(input.len(), |offset| name.len() + offset);
    Ok((&input[..end], input[end..].trim_start()))
}

fn inheritance(
    kind: DeclarationKind,
    mut tail: &str,
    origin: impl Fn(&str) -> Option<Origin>,
) -> Option<(Vec<Parent>, &str)> {
    use DeclarationKind::*;
    let mut parents = Vec::new();
    for clause in ["extends", "implements"] {
        let (word, rest) = words(tail);
        if word != clause {
            continue;
        }
        let implements = clause == "implements";
        if !(matches!(kind, Class | AbstractClass) || kind == Interface && !implements) {
            return None;
        }
        tail = rest;
        loop {
            let (name, rest) = name_token(tail).ok()?;
            if tail.starts_with('[') {
                return None;
            }
            parents.push(Parent {
                name: name.to_owned(),
                implements,
                origin: origin(name),
            });
            if let Some(next) = rest.strip_prefix(',') {
                tail = next.trim_start();
            } else {
                tail = rest;
                break;
            }
        }
    }
    Some((parents, tail))
}

fn mixed_component(line: &str) -> Option<Command> {
    let declaration = crate::ast::mixed_component(line)?;
    if declaration.opens_container {
        return None;
    }
    Some(Command::Declaration {
        declaration_kind: DeclarationKind::Component,
        name: declaration.name,
        alias: declaration.alias,
        stereotypes: declaration.stereotypes,
        method_stereotypes: Vec::new(),
        color: declaration.color,
        spot: None,
        opens_body: false,
        inheritance: Vec::new(),
    })
}

fn section(line: &str) -> Option<Command> {
    let marker = line.chars().next()?;
    let rule = match marker {
        '-' => SectionRule::Solid,
        '.' => SectionRule::Dotted,
        '=' => SectionRule::Double,
        '_' => SectionRule::Thin,
        _ => return None,
    };
    let caption = line.trim_start_matches(marker);
    if line.len() - caption.len() < 2 {
        return None;
    }
    let text = caption.trim_end_matches(marker);
    if !caption.is_empty() && caption.len() - text.len() < 2 {
        return None;
    }
    Some(Command::Separator {
        rule: Some(rule),
        caption: text.trim().to_owned(),
    })
}

fn member_prefix(mut line: &str) -> (&str, Option<Visibility>, bool, bool) {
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
            visibility = match line.as_bytes().first() {
                Some(b'+') => Some(Visibility::Public),
                Some(b'-') => Some(Visibility::Private),
                Some(b'#') => Some(Visibility::Protected),
                Some(b'~') => Some(Visibility::Package),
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
    (line, visibility, is_static, is_abstract)
}

fn member(line: &str, parameter_origin: impl Fn(&str) -> Origin) -> Option<Command> {
    let (line, visibility, is_static, is_abstract) = member_prefix(line);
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
    let ty = ty.trim_end();
    let base = ty.split(['<', '[']).next()?.trim_end();
    if let Some((specifier, _)) = base.split_once(char::is_whitespace) {
        // Type-first members can use compound type specifiers. Free-form
        // text without a recognizable type prefix keeps its authored order.
        if !matches!(
            specifier,
            "signed"
                | "unsigned"
                | "short"
                | "long"
                | "const"
                | "volatile"
                | "struct"
                | "union"
                | "enum"
                | "class"
        ) {
            return None;
        }
    }
    Some((identifier(name)?, Some(member_type(ty)?)))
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
        return Some(Command::Separator {
            rule: None,
            caption: String::new(),
        });
    }
    if let Some(rule) = section(line) {
        return Some(rule);
    }
    let required = line.starts_with('*');
    let line = line.strip_prefix('*').unwrap_or(line).trim_start();
    let (visibility, line) = if required {
        (None, line)
    } else {
        let visibility = match line.chars().next()? {
            '+' => Some(Visibility::Public),
            '-' => Some(Visibility::Private),
            '#' => Some(Visibility::Protected),
            '~' => Some(Visibility::Package),
            _ => None,
        };
        (
            visibility,
            if visibility.is_some() {
                line[1..].trim_start()
            } else {
                line
            },
        )
    };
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
        visibility,
        stereotypes: stereotypes
            .into_iter()
            .map(|role| role.trim().to_owned())
            .collect(),
    })
}

fn field(line: &str) -> Command {
    if let Ok((name, tail)) = name_token(line) {
        if let Some(value) = tail
            .strip_prefix('=')
            .filter(|_| !line.starts_with(['"', '[']))
        {
            return Command::Field {
                name: name.to_owned(),
                value: value.trim().to_owned(),
                text: None,
            };
        }
        if let Some(value) = tail
            .strip_prefix(':')
            .filter(|_| !line.starts_with(['"', '[']))
        {
            return Command::Field {
                name: name.to_owned(),
                value: value.trim().to_owned(),
                text: Some(line.to_owned()),
            };
        }
    }
    Command::Field {
        name: String::new(),
        value: line.to_owned(),
        text: Some(line.to_owned()),
    }
}

pub(crate) fn class_relation_evidence(line: &str) -> bool {
    let Some(Command::Relation {
        arrow,
        left_multiplicity,
        right_multiplicity,
        ..
    }) = relation(DiagramKind::Class, line, false)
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

fn relation(family: DiagramKind, line: &str, class_maps: bool) -> Option<Command> {
    let member_relation = matches!(family, DiagramKind::Class | DiagramKind::Object);
    let member_endpoints =
        family == DiagramKind::Object || family == DiagramKind::Class && class_maps;
    let (left, left_member, tail) = endpoint(line, member_endpoints)?;
    let (left_multiplicity, tail) = if member_relation {
        multiplicity(tail)?
    } else {
        (None, tail)
    };
    let (arrow, tail) = if member_relation {
        crate::styles::connector::class_token(tail)
    } else {
        crate::styles::connector::directional_token(tail)
    };
    let (right_multiplicity, tail) = if member_relation {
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
    let (right, mut right_member, suffix) = endpoint(tail, member_endpoints)?;
    let (color, label) = relation_suffix(suffix).or_else(|| {
        // A right qualifier followed by free text is a colon-prefixed link
        // label. Retry with the unqualified owner and its original suffix.
        right_member.take()?;
        relation_suffix(name_token(tail).ok()?.1)
    })?;
    if line.starts_with('[') || tail.starts_with('[') || arrow.is_empty() {
        return None;
    }
    Some(Command::Relation {
        left: left.to_owned(),
        right: right.to_owned(),
        left_member: left_member.map(str::to_owned),
        right_member: right_member.map(str::to_owned),
        right_member_label: right_member
            .filter(|_| family == DiagramKind::Class)
            .and_then(|_| name_token(tail).ok()?.1.strip_prefix(':'))
            .map(|label| label.trim().to_owned()),
        arrow: arrow.to_owned(),
        left_multiplicity,
        right_multiplicity,
        color: color.map(str::to_owned),
        label: label.map(str::to_owned),
    })
}

fn relation_suffix(suffix: &str) -> Option<(Option<&str>, Option<&str>)> {
    let (color, suffix) = crate::styles::connector::split_suffix(suffix);
    let label = if suffix.is_empty() {
        None
    } else {
        Some(suffix.strip_prefix(':')?.trim())
    };
    Some((color, label))
}

fn endpoint(input: &str, accepts_member: bool) -> Option<(&str, Option<&str>, &str)> {
    let (name, tail) = name_token(input).ok()?;
    if accepts_member
        && !input.starts_with('"')
        && !input[..input.len() - tail.len()].ends_with(char::is_whitespace)
    {
        if let Some(member) = tail.strip_prefix("::") {
            if member.starts_with('"') {
                return None;
            }
            if let Some((member, tail)) = (!member.starts_with('['))
                .then(|| name_token(member).ok())
                .flatten()
            {
                return Some((name, Some(member), tail));
            }
        }
    }
    // At the right endpoint an unattached or empty qualifier can be a
    // relationship label beginning with a colon.
    Some((name, None, tail))
}

fn multiplicity(tail: &str) -> Option<(Option<String>, &str)> {
    if tail.starts_with('"') {
        let (text, rest) = name_token(tail).ok()?;
        Some((Some(text.to_owned()), rest))
    } else {
        Some((None, tail))
    }
}
