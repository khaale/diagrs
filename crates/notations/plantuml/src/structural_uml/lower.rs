use std::collections::HashMap;

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Family, Origin};
use diagrs_structural::uml::{class, deployment, object, use_case};

use super::{Command, DeclarationKind};
use crate::{
    ast::{Ast, DiagramKind, NodeKind},
    uml_presentation,
};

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
    let mut presentation = uml_presentation::Source::new(
        ast,
        match ast.diagram_kind() {
            DiagramKind::Class => "classdiagram",
            DiagramKind::Object => "objectdiagram",
            DiagramKind::UseCase | DiagramKind::Deployment => "componentdiagram",
            _ => unreachable!("structural UML family dispatch"),
        },
    );

    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        let command = match &node.kind {
            NodeKind::StructuralUml(command) => command,
            NodeKind::Recovery { diagnostic } => {
                diagnostics.push(diagnostic.clone());
                continue;
            }
            kind if uml_presentation::handles(kind) => continue,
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
                stereotypes,
                color,
                opens_body,
            } => {
                let mut id = None;
                if !matches!(bodies.last(), Some((None, _))) {
                    let is_package = *declaration_kind == DeclarationKind::Package;
                    let key = alias.as_deref().unwrap_or(name);
                    if !is_package && names.contains_key(key) {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Resolution,
                            "Duplicate structural UML identifier",
                        ));
                    } else {
                        let parent = bodies.last().and_then(|(id, _)| *id);
                        id = model.add_element(
                            *declaration_kind,
                            name,
                            alias.as_deref(),
                            parent,
                            origin,
                        );
                        if let Some(id) = id {
                            if !is_package {
                                names.insert(key, id);
                            }
                            presentation.label(&node.span, name, name, false);
                            if let Err(diagnostic) = presentation.declaration(
                                &node.span,
                                declaration_kind.style_role(),
                                stereotypes,
                                color.as_deref(),
                                alias.as_ref().is_some_and(|alias| alias != name),
                                *opens_body,
                            ) {
                                diagnostics.push(diagnostic);
                            }
                        } else {
                            diagnostics.push(located(
                                origin,
                                DiagnosticKind::Unsupported,
                                "Unsupported structural UML containment",
                            ));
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
                relations.push((command, origin, &node.span));
            }
            Command::Relation { .. } => {}
            Command::Attribute { .. }
            | Command::Operation { .. }
            | Command::EnumLiteral { .. }
            | Command::Field { .. } => {
                if let Some((Some(owner), _)) = bodies.last() {
                    model.add_member(*owner, command, origin);
                    if let Command::Field { name, value } = command {
                        let raw = ast.expanded.text().slice(&node.span).unwrap();
                        presentation.label(&node.span, raw, &format!("{name} = {value}"), false);
                    }
                }
            }
        }
    }

    for (_, origin) in bodies {
        diagnostics.push(located(origin, DiagnosticKind::Syntax, "Unclosed UML body"));
    }
    // Resolve relations after declarations so an arrow can precede either endpoint.
    for (command, origin, span) in relations {
        let Command::Relation {
            left,
            right,
            arrow,
            color,
            label,
        } = command
        else {
            unreachable!("only relations are deferred");
        };
        use crate::styles::connector::ConnectorStyle;
        let description = matches!(
            ast.diagram_kind(),
            DiagramKind::Deployment | DiagramKind::UseCase
        );
        let connector = if description {
            ConnectorStyle::from_description_token(arrow)
        } else {
            ConnectorStyle::from_token(arrow, Some(diagrs_core::DashPattern::DASHED))
        }
        .and_then(|(bare, mut style)| {
            if description {
                style.punctuation(&bare);
            } else if bare.contains('~') {
                return None;
            }
            if let Some(color) = color {
                style.trailing_color(color)?;
            }
            Some((arrow_kind(&bare)?, style))
        });
        let Some(((kind, reverse), style)) = connector else {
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
        } else {
            let label = if ast.diagram_kind() == DiagramKind::UseCase
                && matches!(kind, ArrowKind::DottedDirected)
            {
                label
                    .as_deref()
                    .map(|label| use_case_label(label).map_or(Some(label), |(_, detail)| detail))
                    .flatten()
            } else {
                label.as_deref()
            };
            if let Some(label) = label {
                presentation.relation_label(span, label);
            }
            presentation.connector(span, &style);
        }
    }
    presentation
        .attach(Block::new::<F>(ast.expanded.source.clone(), model).with_diagnostics(diagnostics))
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
    if body.is_empty()
        || !body
            .bytes()
            .all(|ch| matches!(ch, b'-' | b'=' | b'~' | b'.'))
    {
        return None;
    }
    let body = if body.contains('.') { "." } else { "-" };
    let kind = match (body, head) {
        ("-" | ".", "") => Solid,
        ("-", ">") => Directed,
        (".", ">") => DottedDirected,
        ("-", "|") => Generalization,
        (".", "|") => Realization,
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

#[derive(Clone, Copy)]
enum ClassItem {
    Classifier(class::ClassifierId),
    Package(class::PackageId),
}

impl UmlModel for class::Model {
    type Id = ClassItem;

    fn add_element(
        &mut self,
        kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id> {
        let package = match parent {
            Some(ClassItem::Package(id)) => Some(id),
            None => None,
            Some(ClassItem::Classifier(_)) => return None,
        };
        let alias = alias.map(str::to_owned);
        let kind = match kind {
            DeclarationKind::Package => {
                return self
                    .add_package(name.into(), alias, package, origin.clone())
                    .map(ClassItem::Package)
            }
            DeclarationKind::Class => class::ClassifierKind::Class,
            DeclarationKind::AbstractClass => class::ClassifierKind::AbstractClass,
            DeclarationKind::Interface => class::ClassifierKind::Interface,
            DeclarationKind::Enum => class::ClassifierKind::Enum,
            _ => unreachable!("class declaration"),
        };
        let classifier = match package {
            Some(package) => {
                self.add_classifier_in(kind, name.into(), alias, package, origin.clone())?
            }
            None => self.add_classifier(kind, name.into(), alias, origin.clone()),
        };
        Some(ClassItem::Classifier(classifier))
    }

    fn add_member(&mut self, owner: Self::Id, command: &Command, origin: &Origin) {
        let ClassItem::Classifier(owner) = owner else {
            return;
        };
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
        let (ClassItem::Classifier(from), ClassItem::Classifier(to)) = (from, to) else {
            return false;
        };
        let kind = match kind {
            ArrowKind::Solid => Association,
            ArrowKind::Directed | ArrowKind::DottedDirected => DirectedAssociation,
            ArrowKind::Generalization => Inheritance,
            ArrowKind::Realization => Realization,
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
            ArrowKind::Directed | ArrowKind::DottedDirected => DirectedLink,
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
            ArrowKind::Solid => (Association, label),
            ArrowKind::Directed => (DirectedAssociation, label),
            ArrowKind::DottedDirected => label
                .and_then(use_case_label)
                .unwrap_or((DirectedAssociation, label)),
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
            ArrowKind::Directed | ArrowKind::DottedDirected => DirectedConnection,
            _ => return false,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .is_some()
    }
}
