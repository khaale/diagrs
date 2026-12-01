use std::collections::{hash_map::Entry, HashMap};

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Family, Origin};
use diagrs_structural::uml::{class, deployment, object, use_case};

use super::{Command, DeclarationKind};
use crate::ast::{Ast, DiagramKind, NodeKind};

pub(crate) fn lower(ast: &Ast<'_>) -> Block {
    match ast.diagram_kind() {
        DiagramKind::Class => lower_family::<class::Class>(ast),
        DiagramKind::Object => lower_family::<object::Object>(ast),
        DiagramKind::UseCase => lower_family::<use_case::UseCase>(ast),
        DiagramKind::Deployment => lower_family::<deployment::Deployment>(ast),
        _ => unreachable!("structural UML family dispatch"),
    }
}

fn lower_family<F>(ast: &Ast<'_>) -> Block
where
    F: Family,
    F::Model: UmlModel,
{
    let mut model = F::Model::default();
    let mut diagnostics = ast.expanded.diagnostics.clone();
    let mut names = HashMap::new();
    let mut bodies = Vec::<(Option<_>, &Origin)>::new();
    let mut relations = Vec::new();

    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        let command = match &node.kind {
            NodeKind::StructuralUml(command) => command,
            NodeKind::Recovery { diagnostic } => {
                diagnostics.push(diagnostic.clone());
                continue;
            }
            _ => {
                diagnostics.push(located(
                    origin,
                    DiagnosticKind::Unsupported,
                    "This presentation directive has no structural UML analysis support",
                ));
                continue;
            }
        };
        match command {
            Command::Declaration {
                declaration_kind,
                name,
                alias,
                opens_body,
            } => {
                let mut id = None;
                if !matches!(bodies.last(), Some((None, _))) {
                    match names.entry(alias.as_deref().unwrap_or(name)) {
                        Entry::Occupied(_) => diagnostics.push(located(
                            origin,
                            DiagnosticKind::Resolution,
                            "Duplicate structural UML identifier",
                        )),
                        Entry::Vacant(entry) => {
                            let parent = bodies.last().and_then(|(id, _)| *id);
                            id = model.add_element(
                                *declaration_kind,
                                name,
                                alias.as_deref(),
                                parent,
                                origin,
                            );
                            if let Some(id) = id {
                                entry.insert(id);
                            } else {
                                diagnostics.push(located(
                                    origin,
                                    DiagnosticKind::Unsupported,
                                    "Unsupported structural UML containment",
                                ));
                            }
                        }
                    }
                }
                if *opens_body {
                    bodies.push((id, origin));
                }
            }
            Command::CloseBody => {
                bodies.pop();
            }
            Command::Relation { .. } if !matches!(bodies.last(), Some((None, _))) => {
                relations.push((command, origin));
            }
            Command::Relation { .. } => {}
            Command::Attribute { .. }
            | Command::Operation { .. }
            | Command::EnumLiteral { .. }
            | Command::Field { .. } => {
                if let Some((Some(owner), _)) = bodies.last() {
                    model.add_member(*owner, command, origin);
                }
            }
        }
    }

    for (_, origin) in bodies {
        diagnostics.push(located(origin, DiagnosticKind::Syntax, "Unclosed UML body"));
    }
    // Resolve relations after declarations so an arrow can precede either endpoint.
    for (command, origin) in relations {
        let Command::Relation {
            left,
            right,
            arrow,
            label,
        } = command
        else {
            unreachable!("only relations are deferred");
        };
        let Some((kind, reverse)) = arrow_kind(arrow) else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Unsupported,
                "Unsupported UML arrow",
            ));
            continue;
        };
        let (Some(&left), Some(&right)) = (names.get(left.as_str()), names.get(right.as_str()))
        else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Resolution,
                "UML arrow endpoint requires an explicit declaration",
            ));
            continue;
        };
        let (from, to) = if reverse {
            (right, left)
        } else {
            (left, right)
        };
        if !model.add_relation(kind, from, to, label.as_deref(), origin) {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Unsupported,
                "Unsupported UML relation or endpoint types",
            ));
        }
    }
    Block::new::<F>(ast.expanded.source.clone(), model).with_diagnostics(diagnostics)
}

fn located(origin: &Origin, kind: DiagnosticKind, message: &str) -> Diagnostic {
    Diagnostic::located(kind, message, origin.location().clone())
}

#[derive(Clone, Copy)]
enum ArrowKind {
    Solid,
    Directed,
    DottedDirected,
    Generalization,
    Realization,
}

fn arrow_kind(token: &str) -> Option<(ArrowKind, bool)> {
    use ArrowKind::*;
    let (body, reverse, head) = if let Some(body) = token.strip_prefix("<|") {
        (body, true, "|")
    } else if let Some(body) = token.strip_suffix("|>") {
        (body, false, "|")
    } else if let Some(body) = token.strip_prefix('<') {
        (body, true, ">")
    } else if let Some(body) = token.strip_suffix('>') {
        (body, false, ">")
    } else {
        (token, false, "")
    };
    let kind = match (body, head) {
        ("-" | "--", "") => Solid,
        ("-" | "--", ">") => Directed,
        ("." | "..", ">") => DottedDirected,
        ("-" | "--", "|") => Generalization,
        ("." | "..", "|") => Realization,
        _ => return None,
    };
    Some((kind, reverse))
}

trait UmlModel: Default {
    type Id: Copy;

    fn add_element(
        &mut self,
        kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id>;

    fn add_member(&mut self, _owner: Self::Id, _command: &Command, _origin: &Origin) {}

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        origin: &Origin,
    ) -> bool;
}

impl UmlModel for class::Model {
    type Id = class::ClassifierId;

    fn add_element(
        &mut self,
        kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        _parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id> {
        let kind = match kind {
            DeclarationKind::Class => class::ClassifierKind::Class,
            DeclarationKind::AbstractClass => class::ClassifierKind::AbstractClass,
            DeclarationKind::Interface => class::ClassifierKind::Interface,
            DeclarationKind::Enum => class::ClassifierKind::Enum,
            _ => unreachable!("class declaration"),
        };
        Some(self.add_classifier(kind, name.into(), alias.map(str::to_owned), origin.clone()))
    }

    fn add_member(&mut self, owner: Self::Id, command: &Command, origin: &Origin) {
        match command {
            Command::Attribute {
                name,
                type_name,
                visibility,
            } => self.add_attribute(
                owner,
                name.clone(),
                type_name.clone(),
                *visibility,
                origin.clone(),
            ),
            Command::Operation {
                name,
                type_name,
                visibility,
                parameters,
            } => self.add_operation(
                owner,
                name.clone(),
                type_name.clone(),
                *visibility,
                parameters
                    .iter()
                    .map(|parameter| class::Parameter {
                        name: parameter.name.clone(),
                        type_name: parameter.type_name.clone(),
                        origin: parameter.origin.clone(),
                    })
                    .collect(),
                origin.clone(),
            ),
            Command::EnumLiteral { name } => self.add_member(
                owner,
                class::MemberKind::EnumLiteral,
                name.clone(),
                None,
                origin.clone(),
            ),
            _ => unreachable!("class member"),
        };
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        origin: &Origin,
    ) -> bool {
        use class::RelationKind::*;
        let kind = match kind {
            ArrowKind::Solid => Association,
            ArrowKind::Directed => DirectedAssociation,
            ArrowKind::Generalization => Inheritance,
            ArrowKind::Realization => Realization,
            ArrowKind::DottedDirected => return false,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .is_some()
    }
}

impl UmlModel for object::Model {
    type Id = object::ObjectId;

    fn add_element(
        &mut self,
        _kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        _parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id> {
        Some(self.add_object(name.into(), alias.map(str::to_owned), origin.clone()))
    }

    fn add_member(&mut self, owner: Self::Id, command: &Command, origin: &Origin) {
        let Command::Field { name, value } = command else {
            unreachable!("object field");
        };
        self.add_field(owner, name.clone(), value.clone(), origin.clone());
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        origin: &Origin,
    ) -> bool {
        use object::RelationKind::*;
        let kind = match kind {
            ArrowKind::Solid => Link,
            ArrowKind::Directed => DirectedLink,
            _ => return false,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .is_some()
    }
}

impl UmlModel for use_case::Model {
    type Id = use_case::ElementId;

    fn add_element(
        &mut self,
        kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id> {
        let kind = match kind {
            DeclarationKind::Actor => use_case::ElementKind::Actor,
            DeclarationKind::UseCase => use_case::ElementKind::UseCase,
            DeclarationKind::Boundary => use_case::ElementKind::Boundary,
            _ => unreachable!("use case declaration"),
        };
        self.add_element(
            kind,
            name.into(),
            alias.map(str::to_owned),
            parent,
            origin.clone(),
        )
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        origin: &Origin,
    ) -> bool {
        use use_case::RelationKind::*;
        let (kind, label) = match kind {
            ArrowKind::Solid | ArrowKind::Directed => (Association, label),
            ArrowKind::DottedDirected => {
                let Some((kind, detail)) = label.and_then(use_case_label) else {
                    return false;
                };
                (kind, detail)
            }
            _ => return false,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .is_some()
    }
}

fn use_case_label(label: &str) -> Option<(use_case::RelationKind, Option<&str>)> {
    use use_case::RelationKind::*;
    if let Some(detail) = label.strip_prefix("<<include>>") {
        let detail = detail.trim();
        Some((Include, (!detail.is_empty()).then_some(detail)))
    } else if let Some(detail) = label.strip_prefix("<<extend>>") {
        let detail = detail.trim();
        Some((Extend, (!detail.is_empty()).then_some(detail)))
    } else if label.eq_ignore_ascii_case("include") {
        Some((Include, Some(label)))
    } else if label.eq_ignore_ascii_case("extend") || label.eq_ignore_ascii_case("extends") {
        Some((Extend, Some(label)))
    } else {
        None
    }
}

impl UmlModel for deployment::Model {
    type Id = deployment::ElementId;

    fn add_element(
        &mut self,
        kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id> {
        let kind = match kind {
            DeclarationKind::Node => deployment::ElementKind::Node,
            DeclarationKind::Artifact => deployment::ElementKind::Artifact,
            _ => unreachable!("deployment declaration"),
        };
        self.add_element(
            kind,
            name.into(),
            alias.map(str::to_owned),
            parent,
            origin.clone(),
        )
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        origin: &Origin,
    ) -> bool {
        use deployment::RelationKind::*;
        let kind = match kind {
            ArrowKind::Solid => Connection,
            ArrowKind::Directed => DirectedConnection,
            _ => return false,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .is_some()
    }
}
