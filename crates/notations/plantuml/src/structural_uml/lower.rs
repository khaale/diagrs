use std::collections::HashMap;

use diagrs_core::{
    Block, Diagnostic, DiagnosticKind, Direction, Family, Origin, UmlNodeKey, VisualGroup,
};
use diagrs_structural::uml::{class, deployment, object, use_case};

use super::{Command, DeclarationKind};
use crate::{
    ast::{Ast, DiagramKind, NodeKind},
    uml_presentation,
    visibility::{self, Selector},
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
    let mut bodies = Vec::<(Option<_>, &Origin, String)>::new();
    let mut relations = Vec::new();
    let mut declarations = Vec::new();
    let mut directives = Vec::new();
    let mut groups = Vec::<VisualGroup<UmlNodeKey>>::new();
    let mut linked = std::collections::HashSet::new();
    let mut presentation = uml_presentation::Source::new(
        ast,
        match ast.diagram_kind() {
            DiagramKind::Class => "classdiagram",
            DiagramKind::Object => "objectdiagram",
            DiagramKind::UseCase | DiagramKind::Deployment => "componentdiagram",
            _ => unreachable!("structural UML family dispatch"),
        },
    );

    // PlantUML has a vertical default independently of the chosen layout engine.
    if ast.diagram_kind() == DiagramKind::UseCase {
        presentation.data_mut().default_direction = Some(Direction::Down);
    }
    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        let command = match &node.kind {
            NodeKind::StructuralUml(command) => command,
            NodeKind::Shared(crate::ast::shared::Command::Visibility {
                show,
                selector,
                entity_only,
            }) => {
                let package = bodies
                    .last()
                    .map(|(_, _, name)| name.clone())
                    .unwrap_or_default();
                let selector = Selector::parse(selector, *entity_only);
                if let Selector::Portion { target, portion } = selector {
                    if visibility::stereotype_portion(portion)
                        && !target.is_empty()
                        && visibility::role(target).is_none()
                        && !visibility::is_classifier_kind(
                            target,
                            ast.diagram_kind() == DiagramKind::Class,
                        )
                        && !visibility::portion_name(target).is_some_and(|name| {
                            let scoped = format!("{package}.{name}");
                            declarations.iter().any(|decl: &ViewDeclaration<'_, _>| {
                                decl.name == name
                                    || decl.qualified == name
                                    || decl.qualified == scoped
                            })
                        })
                    {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Resolution,
                            "Unknown stereotype portion selector",
                        ));
                        continue;
                    }
                }
                directives.push((*show, selector, origin, package));
                continue;
            }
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
                spot,
                opens_body,
            } => {
                let mut id = None;
                let key = alias.as_deref().unwrap_or(name);
                let qualified = if ast.diagram_kind() == DiagramKind::Class {
                    bodies
                        .last()
                        .map_or_else(|| key.to_owned(), |(_, _, name)| format!("{name}.{key}"))
                } else {
                    key.to_owned()
                };
                if !matches!(bodies.last(), Some((None, _, _))) {
                    let is_package = *declaration_kind == DeclarationKind::Package;
                    if !is_package && names.contains_key(key) {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Resolution,
                            "Duplicate structural UML identifier",
                        ));
                    } else {
                        let parent = bodies.last().and_then(|(id, _, _)| *id);
                        id = model.add_element(
                            *declaration_kind,
                            name,
                            alias.as_deref(),
                            parent,
                            origin,
                        );
                        if let Some(id) = id {
                            model.set_stereotypes(id, stereotypes);
                            if let Some(spot) = spot {
                                model.set_spot(id, spot.clone());
                            }
                            if !is_package {
                                names.insert(key, id);
                            }
                            declarations.push(ViewDeclaration {
                                id,
                                name: key,
                                qualified: qualified.clone(),
                                roles: stereotypes,
                                parent,
                            });
                            let key = id.into();
                            if let Some(group) = groups.last_mut() {
                                group.members.push(key);
                            }
                            presentation
                                .data_mut()
                                .node_stereotypes
                                .entry(key)
                                .or_insert_with(|| stereotypes.to_vec());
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
                    bodies.push((id, origin, qualified));
                }
            }
            Command::Together => groups.push(VisualGroup {
                label: String::new(),
                members: Vec::new(),
                origin: origin.clone(),
            }),
            Command::EndTogether => presentation.data_mut().groups.push(groups.pop().unwrap()),
            Command::CloseBody => {
                bodies.pop();
            }
            Command::Relation { .. } if !matches!(bodies.last(), Some((None, _, _))) => {
                relations.push((
                    command,
                    origin,
                    &node.span,
                    RelationContext {
                        parent: bodies.last().and_then(|(id, _, _)| *id),
                        scope: bodies.last().map(|(_, _, name)| name.clone()),
                        group: groups.last().map(|group| group.origin.clone()),
                    },
                ));
            }
            Command::Relation { .. } => {}
            Command::Attribute { .. }
            | Command::Operation { .. }
            | Command::EnumLiteral { .. }
            | Command::EntityField { .. }
            | Command::Separator
            | Command::Field { .. } => {
                if let Some((Some(owner), _, _)) = bodies.last() {
                    model.add_member(*owner, command, origin);
                    if let Command::Field { name, value } = command {
                        let raw = ast.expanded.text().slice(&node.span).unwrap();
                        presentation.label(&node.span, raw, &format!("{name} = {value}"), false);
                    }
                }
            }
        }
    }

    for group in groups {
        diagnostics.push(located(
            &group.origin,
            DiagnosticKind::Syntax,
            "Unclosed together group",
        ));
    }
    for (_, origin, _) in bodies {
        diagnostics.push(located(origin, DiagnosticKind::Syntax, "Unclosed UML body"));
    }
    // Resolve relations after declarations so an arrow can precede either endpoint.
    for (command, origin, span, context) in relations {
        let Command::Relation {
            left,
            right,
            arrow,
            left_multiplicity,
            right_multiplicity,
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
            Some((
                arrow_kind(&bare, ast.diagram_kind() == DiagramKind::Class)?,
                style,
            ))
        });
        let Some(((kind, reverse, hint), style)) = connector else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Unsupported,
                "Unsupported UML arrow",
            ));
            continue;
        };
        let allow_implicit = ast.diagram_kind() == DiagramKind::Class
            && (kind.has_class_ending()
                || left_multiplicity.is_some()
                || right_multiplicity.is_some());
        let mut resolve = |name| {
            if let Some(&id) = names.get(name) {
                Some(id)
            } else if allow_implicit {
                let id = model.add_element(
                    DeclarationKind::Class,
                    name,
                    None,
                    context.parent,
                    origin,
                )?;
                names.insert(name, id);
                if let Err(diagnostic) = presentation.declaration(
                    span,
                    DeclarationKind::Class.style_role(),
                    &[],
                    None,
                    false,
                    false,
                ) {
                    diagnostics.push(diagnostic);
                }
                if let Some(group) = presentation
                    .data_mut()
                    .groups
                    .iter_mut()
                    .find(|group| context.group.as_ref() == Some(&group.origin))
                {
                    group.members.push(id.into());
                }
                declarations.push(ViewDeclaration {
                    id,
                    name,
                    qualified: context
                        .scope
                        .as_ref()
                        .map_or_else(|| name.to_owned(), |scope| format!("{scope}.{name}")),
                    roles: &[],
                    parent: context.parent,
                });
                Some(id)
            } else {
                None
            }
        };
        let (Some(left), Some(right)) = (resolve(left.as_str()), resolve(right.as_str())) else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Resolution,
                "UML arrow endpoint requires an explicit declaration",
            ));
            continue;
        };
        let (from, to, multiplicities) = if reverse {
            (
                right,
                left,
                [right_multiplicity.as_deref(), left_multiplicity.as_deref()],
            )
        } else {
            (
                left,
                right,
                [left_multiplicity.as_deref(), right_multiplicity.as_deref()],
            )
        };
        let Some(relation_id) =
            model.add_relation(kind, from, to, label.as_deref(), multiplicities, origin)
        else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Unsupported,
                "Unsupported UML relation or endpoint types",
            ));
            continue;
        };
        linked.insert(left);
        linked.insert(right);
        let sideways = presentation.sideways();
        let direction = hint
            .map(|direction| crate::ast::placement_direction(direction, sideways, reverse))
            .or_else(|| {
                // A left-facing Use Case arrow still ranks the authored
                // left endpoint before the right endpoint.
                (ast.diagram_kind() == DiagramKind::UseCase && reverse).then_some(if sideways {
                    Direction::Left
                } else {
                    Direction::Up
                })
            });
        if let Some(direction) = direction {
            presentation
                .data_mut()
                .relation_directions
                .insert(relation_id, direction);
        }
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
    apply_visibility(
        ast.diagram_kind(),
        directives,
        &declarations,
        &mut linked,
        presentation.data_mut(),
        &mut diagnostics,
    );
    presentation
        .attach(Block::new::<F>(ast.expanded.source.clone(), model).with_diagnostics(diagnostics))
}

struct RelationContext<Id> {
    parent: Option<Id>,
    scope: Option<String>,
    group: Option<Origin>,
}

struct ViewDeclaration<'a, Id> {
    id: Id,
    name: &'a str,
    qualified: String,
    roles: &'a [String],
    parent: Option<Id>,
}

fn apply_visibility<Id: Copy + Eq + std::hash::Hash + Into<UmlNodeKey>>(
    family: DiagramKind,
    directives: Vec<(bool, Selector<'_>, &Origin, String)>,
    declarations: &[ViewDeclaration<'_, Id>],
    linked: &mut std::collections::HashSet<Id>,
    view: &mut diagrs_core::UmlPresentation,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if directives.is_empty() {
        return;
    }
    for decl in declarations.iter().rev() {
        if linked.contains(&decl.id) {
            if let Some(parent) = decl.parent {
                linked.insert(parent);
            }
        }
    }
    for (show, selector, origin, package) in directives {
        let scoped_name;
        let selector = if family == DiagramKind::Class && !package.is_empty() {
            match selector {
                Selector::Name(name) => {
                    scoped_name = format!("{package}.{name}");
                    Selector::Name(&scoped_name)
                }
                Selector::Role(_) | Selector::Tag | Selector::Unlinked => continue,
                other => other,
            }
        } else {
            selector
        };
        match selector {
            Selector::Portion { target, portion } if visibility::stereotype_portion(portion) => {
                // Java's package-qualified portion gender loses its label
                // selector and acts as a global rule in the Class label view.
                let global =
                    target.is_empty() || (family == DiagramKind::Class && !package.is_empty());
                let role = visibility::role(target);
                let name = visibility::portion_name(target);
                let kind = visibility::is_classifier_kind(target, family == DiagramKind::Class);
                for decl in declarations {
                    let object_selected = family == DiagramKind::Object
                        && (target.eq_ignore_ascii_case("object")
                            || (!kind && name == Some(decl.name)));
                    if !decl.roles.is_empty()
                        && (global
                            || object_selected
                            || role
                                .is_some_and(|role| decl.roles.iter().any(|label| label == role)))
                    {
                        visibility::apply_label_rule(
                            view.node_stereotypes
                                .entry(decl.id.into())
                                .or_insert_with(|| decl.roles.to_vec()),
                            decl.roles,
                            if global || family == DiagramKind::Object {
                                None
                            } else {
                                role
                            },
                            show,
                        );
                    }
                }
            }
            Selector::Portion { .. } | Selector::Unsupported => diagnostics.push(located(
                origin,
                DiagnosticKind::Unsupported,
                "Unsupported structural UML visibility selector",
            )),
            Selector::Tag => {} // This declaration subset has no stereotags.
            selector => {
                for decl in declarations {
                    if selector.entity_matches(
                        &decl.qualified,
                        decl.roles,
                        linked.contains(&decl.id),
                    ) {
                        if show {
                            view.hidden.remove(&decl.id.into());
                        } else {
                            view.hidden.insert(decl.id.into());
                        }
                    }
                }
            }
        }
    }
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
    Composition,
    Aggregation,
    EntityRelationship(Option<class::Cardinality>, Option<class::Cardinality>),
}

impl ArrowKind {
    fn has_class_ending(self) -> bool {
        matches!(
            self,
            Self::Composition | Self::Aggregation | Self::EntityRelationship(..)
        )
    }
}

pub(super) fn class_relation_evidence(arrow: &str, has_multiplicity: bool) -> bool {
    crate::styles::connector::ConnectorStyle::from_token(arrow, None)
        .and_then(|(bare, _)| {
            (!bare.contains('~'))
                .then(|| arrow_kind(&bare, true))
                .flatten()
        })
        .is_some_and(|(kind, _, _)| has_multiplicity || kind.has_class_ending())
}

fn arrow_kind(token: &str, classifier: bool) -> Option<(ArrowKind, bool, Option<Direction>)> {
    use ArrowKind::*;
    let classified = classifier.then(|| class_endings(token)).flatten();
    let (body, reverse, head) = if let Some((body, reverse, _)) = classified {
        (body, reverse, "")
    } else if let Some(body) = token.strip_prefix("<|") {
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
    let shaft = |ch| matches!(ch, '-' | '=' | '~' | '.');
    let remainder = body.trim_start_matches(shaft);
    let direction = if remainder.is_empty() {
        None
    } else {
        let word = remainder.trim_end_matches(shaft);
        if word.len() == remainder.len() || body.len() == remainder.len() {
            return None;
        }
        Some(crate::ast::direction_hint(word)?)
    };
    if body.is_empty() {
        return None;
    }
    if let Some((_, _, kind)) = classified {
        return Some((kind, reverse, direction));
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
    Some((kind, reverse, direction))
}

fn class_endings(token: &str) -> Option<(&str, bool, ArrowKind)> {
    use class::Cardinality::*;
    let left = [
        ("}o", ZeroOrMany),
        ("}|", OneOrMany),
        ("|o", ZeroOrOne),
        ("||", ExactlyOne),
        ("}", Many),
    ];
    let right = [
        ("o{", ZeroOrMany),
        ("|{", OneOrMany),
        ("o|", ZeroOrOne),
        ("||", ExactlyOne),
        ("{", Many),
    ];
    let l = left
        .iter()
        .find_map(|(end, card)| token.strip_prefix(end).map(|body| (body, *card)));
    let (body, from) = l.map_or((token, None), |(body, card)| (body, Some(card)));
    let r = right
        .iter()
        .find_map(|(end, card)| body.strip_suffix(end).map(|body| (body, *card)));
    let (body, to) = r.map_or((body, None), |(body, card)| (body, Some(card)));
    if from.is_some() || to.is_some() {
        return Some((body, false, ArrowKind::EntityRelationship(from, to)));
    }
    [('*', ArrowKind::Composition), ('o', ArrowKind::Aggregation)]
        .into_iter()
        .find_map(|(end, kind)| {
            token
                .strip_prefix(end)
                .map(|body| (body, false, kind))
                .or_else(|| token.strip_suffix(end).map(|body| (body, true, kind)))
        })
}

trait UmlModel: Default {
    type Id: Copy + Eq + std::hash::Hash + Into<UmlNodeKey>;

    fn add_element(
        &mut self,
        kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id>;

    fn set_stereotypes(&mut self, _owner: Self::Id, _stereotypes: &[String]) {}

    fn set_spot(&mut self, _owner: Self::Id, _spot: class::Spot) {}

    fn add_member(&mut self, _owner: Self::Id, _command: &Command, _origin: &Origin) {}

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        _multiplicities: [Option<&str>; 2],
        origin: &Origin,
    ) -> Option<usize>;
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum ClassItem {
    Classifier(class::ClassifierId),
    Package(class::PackageId),
}

impl From<ClassItem> for UmlNodeKey {
    fn from(id: ClassItem) -> Self {
        match id {
            ClassItem::Classifier(id) => id.into(),
            ClassItem::Package(id) => Self::Package(id.index()),
        }
    }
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
            DeclarationKind::Entity => class::ClassifierKind::Entity,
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

    fn set_stereotypes(&mut self, owner: Self::Id, stereotypes: &[String]) {
        if let ClassItem::Classifier(id) = owner {
            self.set_stereotypes(id, stereotypes.to_vec());
        }
    }

    fn set_spot(&mut self, owner: Self::Id, spot: class::Spot) {
        if let ClassItem::Classifier(id) = owner {
            self.set_spot(id, spot);
        }
    }

    fn add_member(&mut self, owner: Self::Id, command: &Command, origin: &Origin) {
        let ClassItem::Classifier(owner) = owner else {
            return;
        };
        let (member, details) = match command {
            Command::Attribute {
                name,
                type_name,
                visibility,
                is_static,
            } => (
                self.add_attribute(
                    owner,
                    name.clone(),
                    type_name.clone(),
                    *visibility,
                    origin.clone(),
                ),
                class::MemberDetails {
                    is_static: *is_static,
                    ..Default::default()
                },
            ),
            Command::Operation {
                name,
                type_name,
                visibility,
                parameters,
                is_static,
                is_abstract,
            } => (
                self.add_operation(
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
                class::MemberDetails {
                    is_static: *is_static,
                    is_abstract: *is_abstract,
                    ..Default::default()
                },
            ),
            Command::EntityField {
                name,
                type_name,
                required,
                stereotypes,
            } => (
                self.add_attribute(owner, name.clone(), type_name.clone(), None, origin.clone()),
                class::MemberDetails {
                    required: *required,
                    stereotypes: stereotypes.clone(),
                    ..Default::default()
                },
            ),
            Command::EnumLiteral { name } => (
                self.add_member(
                    owner,
                    class::MemberKind::EnumLiteral,
                    name.clone(),
                    None,
                    origin.clone(),
                ),
                Default::default(),
            ),
            Command::Separator => (
                self.add_member(
                    owner,
                    class::MemberKind::Separator,
                    String::new(),
                    None,
                    origin.clone(),
                ),
                Default::default(),
            ),
            _ => unreachable!("class member"),
        };
        if let Some(member) = member {
            self.set_member_details(member, details);
        }
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        multiplicities: [Option<&str>; 2],
        origin: &Origin,
    ) -> Option<usize> {
        use class::RelationKind::*;
        let (ClassItem::Classifier(from), ClassItem::Classifier(to)) = (from, to) else {
            return None;
        };
        let (kind, from_cardinality, to_cardinality) = match kind {
            ArrowKind::Solid => (Association, None, None),
            ArrowKind::Directed | ArrowKind::DottedDirected => (DirectedAssociation, None, None),
            ArrowKind::Generalization => (Inheritance, None, None),
            ArrowKind::Realization => (Realization, None, None),
            ArrowKind::Composition => (Composition, None, None),
            ArrowKind::Aggregation => (Aggregation, None, None),
            ArrowKind::EntityRelationship(from, to) => (EntityRelationship, from, to),
        };
        let id = self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())?;
        if from_cardinality.is_some()
            || to_cardinality.is_some()
            || multiplicities.iter().any(Option::is_some)
        {
            self.set_relation_details(
                id,
                class::RelationDetails {
                    from: class::EndpointDetails {
                        multiplicity: multiplicities[0].map(str::to_owned),
                        cardinality: from_cardinality,
                    },
                    to: class::EndpointDetails {
                        multiplicity: multiplicities[1].map(str::to_owned),
                        cardinality: to_cardinality,
                    },
                },
            );
        }
        Some(id.index())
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
        _multiplicities: [Option<&str>; 2],
        origin: &Origin,
    ) -> Option<usize> {
        use object::RelationKind::*;
        let kind = match kind {
            ArrowKind::Solid => Link,
            ArrowKind::Directed | ArrowKind::DottedDirected => DirectedLink,
            _ => return None,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .map(|id| id.index())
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
        _multiplicities: [Option<&str>; 2],
        origin: &Origin,
    ) -> Option<usize> {
        use use_case::RelationKind::*;
        let (kind, label) = match kind {
            ArrowKind::Solid => (Association, label),
            ArrowKind::Directed => (DirectedAssociation, label),
            ArrowKind::DottedDirected => label
                .and_then(use_case_label)
                .unwrap_or((DirectedAssociation, label)),
            _ => return None,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .map(|id| id.index())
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
        _multiplicities: [Option<&str>; 2],
        origin: &Origin,
    ) -> Option<usize> {
        use deployment::RelationKind::*;
        let kind = match kind {
            ArrowKind::Solid => Connection,
            ArrowKind::Directed | ArrowKind::DottedDirected => DirectedConnection,
            _ => return None,
        };
        self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())
            .map(|id| id.index())
    }
}
