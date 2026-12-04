use std::collections::HashMap;

use diagrs_core::{
    Block, Diagnostic, DiagnosticKind, Direction, ExpansionSpan, Family, Origin, UmlNodeKey,
    VisualGroup,
};
use diagrs_structural::uml::{class, deployment, object, use_case};

use super::{Command, DeclarationKind};
use crate::styles::connector::ConnectorStyle;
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
    let scoped = matches!(ast.diagram_kind(), DiagramKind::Class | DiagramKind::Object);
    let mut names = ScopedNames::default();
    let mut bodies = Vec::<(Option<_>, &Origin, String, DeclarationKind)>::new();
    let mut relations = Vec::new();
    let mut relationship_positions = std::collections::BTreeMap::new();
    let mut entity_positions = std::collections::BTreeMap::new();
    let mut declaration_positions = HashMap::new();
    let mut package_layout = Vec::new();
    let mut declarations = Vec::new();
    let mut directives = Vec::new();
    let mut sectioned_bodies = std::collections::HashSet::new();
    let mut groups = Vec::<VisualGroup<UmlNodeKey>>::new();
    let mut annotation_scopes = HashMap::new();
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

    presentation.data_mut().conventional_layout = Some(crate::ast::conventional_layout(ast));

    // The existing ELK Use Case presentation has a vertical default independently of the chosen layout engine.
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
                    .map(|(_, _, name, _)| name.clone())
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
                directives.push(ViewDirective {
                    show: *show,
                    selector,
                    origin,
                    position: node.span.bytes().start,
                    package,
                    scope: bodies.last().and_then(|(id, ..)| *id),
                });
                continue;
            }
            NodeKind::Shared(crate::ast::shared::Command::Annotation { .. }) => {
                annotation_scopes.insert(
                    node.span.bytes().start,
                    bodies.last().and_then(|(id, ..)| *id),
                );
                continue;
            }
            NodeKind::Shared(
                crate::ast::shared::Command::TextLine(_) | crate::ast::shared::Command::EndText,
            ) => continue,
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
                method_stereotypes,
                color,
                spot,
                opens_body,
                inheritance,
            } => {
                let mut id = None;
                let key = alias.as_deref().unwrap_or(name);
                let qualified = if scoped {
                    bodies
                        .last()
                        .map_or_else(|| key.to_owned(), |(_, _, name, _)| format!("{name}.{key}"))
                } else {
                    key.to_owned()
                };
                if !matches!(bodies.last(), Some((None, ..))) {
                    let enclosure = (ast.diagram_kind() == DiagramKind::Class && *opens_body)
                        .then(|| class_enclosure(*declaration_kind))
                        .flatten();
                    let is_package =
                        *declaration_kind == DeclarationKind::Package || enclosure.is_some();
                    let parent = bodies.last().and_then(|(id, ..)| *id);
                    let scope = parent.filter(|_| scoped);
                    let duplicate_element = (!is_package || enclosure.is_some())
                        && names.elements.contains_key(&(scope, key));
                    let shadows_enclosure = !is_package
                        && names
                            .packages
                            .get(&(scope, key))
                            .is_some_and(|id| names.enclosures.contains(id));
                    if duplicate_element || shadows_enclosure {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Resolution,
                            "Duplicate structural UML identifier",
                        ));
                    } else {
                        id = if let Some(enclosure) = enclosure {
                            model.add_enclosure(enclosure, name, alias.as_deref(), parent, origin)
                        } else {
                            model.add_element(
                                *declaration_kind,
                                name,
                                alias.as_deref(),
                                parent,
                                origin,
                            )
                        };
                        if let Some(id) = id {
                            declaration_positions
                                .entry(id)
                                .or_insert(node.span.bytes().start);
                            if !is_package {
                                entity_positions.insert(node.span.bytes().start, id.into());
                            }
                            model.set_stereotypes(id, stereotypes);
                            if let Some(spot) = spot {
                                model.set_spot(id, spot.clone());
                            }
                            if is_package {
                                if *declaration_kind == DeclarationKind::Package && *opens_body {
                                    package_layout.push((id, scope, origin));
                                }
                                names.packages.insert((scope, key), id);
                                names.package_paths.insert(id, (scope, qualified.clone()));
                                if enclosure.is_some() {
                                    names.enclosures.insert(id);
                                }
                            } else {
                                names.elements.insert((scope, key), id);
                            }
                            for target in inheritance {
                                relations.push(PendingRelation {
                                    left: key,
                                    declared_source: Some(id),
                                    right: &target.name,
                                    arrow: if target.implements { "..|>" } else { "--|>" },
                                    implicit_kind: Some(
                                        if target.implements
                                            || *declaration_kind == DeclarationKind::Interface
                                        {
                                            DeclarationKind::Interface
                                        } else {
                                            DeclarationKind::Class
                                        },
                                    ),
                                    multiplicities: [None, None],
                                    members: [None, None],
                                    right_member_label: None,
                                    color: None,
                                    label: None,
                                    origin: target.origin.as_ref().unwrap_or(origin),
                                    span: &node.span,
                                    context: RelationContext {
                                        parent,
                                        group: groups.last().map(|group| group.origin.clone()),
                                    },
                                });
                            }
                            declarations.push(ViewDeclaration {
                                id,
                                kind: *declaration_kind,
                                name: key,
                                qualified: qualified.clone(),
                                roles: stereotypes,
                                method_stereotypes,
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
                            if let Some(shape) =
                                declaration_kind.package_shape().filter(|_| is_package)
                            {
                                let style = presentation
                                    .data_mut()
                                    .styles
                                    .entry(origin.clone())
                                    .or_default();
                                style.package_shape = Some(diagrs_core::Styled {
                                    value: shape,
                                    origin: origin.clone(),
                                });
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
                    bodies.push((id, origin, qualified, *declaration_kind));
                }
            }
            Command::AllowMixing => {}
            Command::Together => groups.push(VisualGroup {
                label: String::new(),
                members: Vec::new(),
                origin: origin.clone(),
            }),
            Command::EndTogether => presentation.data_mut().groups.push(groups.pop().unwrap()),
            Command::CloseBody => {
                bodies.pop();
            }
            Command::Relation {
                left,
                right,
                left_member,
                right_member,
                right_member_label,
                arrow,
                left_multiplicity,
                right_multiplicity,
                color,
                label,
            } if !matches!(bodies.last(), Some((None, ..))) => {
                relations.push(PendingRelation {
                    left,
                    declared_source: None,
                    right,
                    arrow,
                    implicit_kind: None,
                    multiplicities: [left_multiplicity.as_deref(), right_multiplicity.as_deref()],
                    members: [left_member.as_deref(), right_member.as_deref()],
                    right_member_label: right_member_label.as_deref(),
                    color: color.as_deref(),
                    label: label.as_deref(),
                    origin,
                    span: &node.span,
                    context: RelationContext {
                        parent: bodies.last().and_then(|(id, ..)| *id),
                        group: groups.last().map(|group| group.origin.clone()),
                    },
                });
            }
            Command::Relation { .. } => {}
            Command::Attribute { .. }
            | Command::Operation { .. }
            | Command::EnumLiteral { .. }
            | Command::EntityField { .. }
            | Command::Separator { .. }
            | Command::TextRow { .. }
            | Command::MapEntry { .. }
            | Command::Field { .. } => {
                if let Some((Some(owner), _, _, kind)) = bodies.last() {
                    if ast.diagram_kind() == DiagramKind::Class
                        && match command {
                            Command::Separator { .. } => ast
                                .expanded
                                .text()
                                .slice(&node.span)
                                .is_some_and(|text| text.trim() != "..."),
                            Command::TextRow { text } => {
                                (text != "..." && super::section(text).is_some())
                                    || text.starts_with("|_")
                                    || (text.len() > 1
                                        && text.starts_with('|')
                                        && text.ends_with('|'))
                            }
                            _ => false,
                        }
                    {
                        sectioned_bodies.insert(*owner);
                    }
                    let member = model.add_member(*owner, command, origin).filter(|_| {
                        matches!(
                            kind,
                            DeclarationKind::Class
                                | DeclarationKind::AbstractClass
                                | DeclarationKind::Entity
                        )
                    });
                    match command {
                        Command::Attribute { visibility, .. }
                        | Command::Operation { visibility, .. }
                        | Command::EntityField { visibility, .. } => {
                            if let Some(member) = member {
                                let raw = ast.expanded.text().slice(&node.span).unwrap();
                                let body = match command {
                                    Command::EntityField { required, .. }
                                        if *required || visibility.is_some() =>
                                    {
                                        raw[1..].trim_start()
                                    }
                                    Command::EntityField { .. } => raw,
                                    _ => super::member_prefix(raw).0,
                                };
                                let marker = visibility.and_then(|visibility| {
                                    let symbol = match visibility {
                                        class::Visibility::Public => '+',
                                        class::Visibility::Private => '-',
                                        class::Visibility::Protected => '#',
                                        class::Visibility::Package => '~',
                                    };
                                    raw[..raw.len() - body.len()]
                                        .find(symbol)
                                        .map(|index| &raw[index..index + 1])
                                });
                                let stereotypes = matches!(command,
                                    Command::EntityField { stereotypes, .. }
                                    if !stereotypes.is_empty()
                                );
                                presentation.class_member_label(
                                    &node.span,
                                    member.index(),
                                    raw,
                                    body,
                                    marker,
                                    stereotypes,
                                );
                            }
                        }
                        Command::Field { name, value, text } => {
                            let raw = ast.expanded.text().slice(&node.span).unwrap();
                            let display = text
                                .as_ref()
                                .map_or_else(|| format!("{name} = {value}"), String::clone);
                            presentation.label(&node.span, raw, &display, false);
                        }
                        Command::TextRow { text } => {
                            if let Some(member) = member {
                                if text.len() >= 5 && text.bytes().all(|byte| byte == b'*') {
                                    presentation.class_member_stars(
                                        &node.span,
                                        member.index(),
                                        text,
                                    );
                                } else {
                                    presentation.class_member_label(
                                        &node.span,
                                        member.index(),
                                        text,
                                        text,
                                        None,
                                        false,
                                    );
                                }
                            } else {
                                presentation.label(&node.span, text, text, false);
                            }
                        }
                        Command::Separator { caption, .. } if !caption.is_empty() => {
                            presentation.label(&node.span, caption, caption, false);
                        }
                        _ => {}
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
    for (_, origin, ..) in bodies {
        diagnostics.push(located(origin, DiagnosticKind::Syntax, "Unclosed UML body"));
    }
    for relation in &mut relations {
        let Some(label) = relation.right_member_label else {
            continue;
        };
        // A right-hand Class suffix can be a map key or a colon-prefixed
        // label. Resolve the owner before choosing its meaning.
        if !names
            .resolve(relation.context.parent, relation.right)
            .is_some_and(|id| model.supports_member_endpoint(id))
        {
            relation.members[1] = None;
            relation.label = Some(label);
            relation.color = None;
        }
    }

    let note_aliases = crate::shared::NoteAliases::new(ast);
    let mut note_links = Vec::new();
    relations.retain(|relation| {
        if relation.label.is_some()
            || relation.declared_source.is_some()
            || relation.members.iter().any(Option::is_some)
        {
            return true;
        }
        if let Some(link) = note_aliases.link(
            relation.left,
            relation.right,
            relation.arrow,
            presentation.sideways(),
        ) {
            note_links.push((
                link,
                relation.context.parent.filter(|_| scoped),
                relation.origin,
            ));
            false
        } else {
            true
        }
    });
    let connectors: Vec<_> = relations
        .iter()
        .map(|relation| {
            let description = matches!(
                ast.diagram_kind(),
                DiagramKind::Deployment | DiagramKind::UseCase
            );
            if description {
                ConnectorStyle::from_description_token(relation.arrow)
            } else {
                ConnectorStyle::from_token(relation.arrow, Some(diagrs_core::DashPattern::DASHED))
            }
            .and_then(|(bare, mut style)| {
                if description {
                    style.punctuation(&bare);
                } else if bare.contains('~') {
                    return None;
                }
                if let Some(color) = relation.color {
                    style.trailing_color(color)?;
                }
                Some((
                    arrow_kind(&bare, ast.diagram_kind())?,
                    style,
                    crate::ast::shaft_length(&bare),
                ))
            })
        })
        .collect();
    // Bind available endpoints in authored order so a later implicit clause
    // target cannot shadow an earlier binding. Then retry unresolved names
    // against the final inventory and emit the edges in the same order.
    let mut bindings = vec![[None, None]; relations.len()];
    let needs_early_binding = relations
        .iter()
        .any(|relation| relation.declared_source.is_some());
    let passes = [true, false]
        .into_iter()
        .filter(|&bind| !bind || needs_early_binding)
        .flat_map(|bind| {
            relations
                .iter()
                .zip(&connectors)
                .enumerate()
                .map(move |(index, entry)| (bind, index, entry))
        });
    for (bind, index, (relation, connector)) in passes {
        let PendingRelation {
            left,
            declared_source,
            right,
            implicit_kind,
            multiplicities,
            members,
            label,
            origin,
            span,
            ref context,
            ..
        } = *relation;
        let Some(&((kind, reverse, hint), ref style, length)) = connector.as_ref() else {
            if !bind {
                diagnostics.push(located(
                    origin,
                    DiagnosticKind::Unsupported,
                    "Unsupported UML arrow",
                ));
            }
            continue;
        };
        let scoped_implicit = ast.diagram_kind() == DiagramKind::Class
            && (matches!(kind, ArrowKind::Solid) && context.parent.is_some()
                || hint.is_some()
                    && matches!(
                        kind,
                        ArrowKind::Solid | ArrowKind::Directed | ArrowKind::DottedDirected
                    ));
        let default_kind = implicit_kind.or_else(|| {
            (scoped_implicit
                || ast.diagram_kind() == DiagramKind::Class
                    && (kind.has_class_ending() || multiplicities.iter().any(Option::is_some)))
            .then_some(DeclarationKind::Class)
        });
        let mut resolve = |name, member: Option<&str>| {
            let at = span.bytes().start;
            let mut introduce =
                |id: <F::Model as UmlModel>::Id, declaration_positions: &mut HashMap<_, _>| {
                    // A connector that can create a classifier introduces its
                    // endpoint even when a later explicit declaration was scanned.
                    if default_kind.is_some()
                        && declaration_positions
                            .get(&id)
                            .is_some_and(|&existing| at < existing)
                    {
                        declaration_positions.insert(id, at);
                        entity_positions.insert(at, id.into());
                    }
                    id
                };
            let scope = context.parent.filter(|_| scoped);
            let (parent, name) = if declared_source.is_some() {
                let (parent, local) = names.inline_target(scope, name)?;
                if let Some(&id) = names.elements.get(&(parent, local)) {
                    return Some(introduce(id, &mut declaration_positions));
                }
                (parent, local)
            } else {
                let existing = if scoped_implicit && !name.contains('.') {
                    let available = |id| {
                        declaration_positions
                            .get(&id)
                            .is_some_and(|&seen| seen < at)
                    };
                    // Resolve names already visible at the connector. If the
                    // connector introduces a classifier, its later declaration
                    // can complete it only in the same scope.
                    names
                        .resolve_available(scope, name, available)
                        .or_else(|| names.resolve_enclosure(scope, name, available))
                        .or_else(|| {
                            names
                                .resolve_package(scope, name)
                                .filter(|&id| available(id))
                        })
                        .or_else(|| names.elements.get(&(scope, name)).copied())
                        .or_else(|| names.packages.get(&(scope, name)).copied())
                } else {
                    names
                        .resolve(scope, name)
                        .or_else(|| names.resolve_enclosure(scope, name, |_| true))
                };
                if let Some(id) = existing {
                    if names.package_paths.contains_key(&id) {
                        return Some(id);
                    }
                    return Some(introduce(id, &mut declaration_positions));
                }
                if let Some((package, local)) = name.rsplit_once('.') {
                    (Some(names.resolve_package(scope, package)?), local)
                } else {
                    (context.parent, name)
                }
            };
            if member.is_some() {
                return None;
            }
            let declaration_kind = default_kind?;
            let id = model.add_element(declaration_kind, name, None, parent, origin)?;
            declaration_positions.insert(id, span.bytes().start);
            entity_positions.insert(span.bytes().start, id.into());
            names.elements.insert((parent, name), id);
            if let Err(diagnostic) = presentation.declaration_at(
                origin,
                declaration_kind.style_role(),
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
                kind: declaration_kind,
                name,
                qualified: names.qualify(parent, name),
                roles: &[],
                method_stereotypes: &[],
                parent,
            });
            Some(id)
        };
        let [bound_left, bound_right] = bindings[index];
        let endpoints = [
            bound_left
                .or(declared_source)
                .or_else(|| resolve(left, members[0])),
            bound_right.or_else(|| resolve(right, members[1])),
        ];
        if bind {
            bindings[index] = endpoints;
            continue;
        }
        let [Some(left), Some(right)] = endpoints else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Resolution,
                "UML arrow endpoint requires an explicit declaration",
            ));
            continue;
        };
        let (from, to, ends) = if reverse {
            (
                right,
                left,
                RelationEnds {
                    multiplicities: [multiplicities[1], multiplicities[0]],
                    members: [members[1], members[0]],
                },
            )
        } else {
            (
                left,
                right,
                RelationEnds {
                    multiplicities,
                    members,
                },
            )
        };
        let Some(relation_id) = model.add_relation(kind, from, to, label, ends, origin) else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Unsupported,
                "Unsupported UML relation or endpoint types",
            ));
            continue;
        };
        relationship_positions.insert(span.bytes().start, relation_id);
        linked.insert(left);
        linked.insert(right);
        let sideways = presentation.sideways();
        presentation.data_mut().relation_tracks.insert(
            relation_id,
            crate::ast::link_track(length, hint, sideways, reverse),
        );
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
            label.and_then(|label| use_case_label(label).map_or(Some(label), |(_, detail)| detail))
        } else {
            label
        };
        if let Some(label) = label {
            presentation.relation_label(span, label);
        }
        presentation.connector_at(origin, style);
    }
    presentation.annotations_with_labels(
        |labels, node, name| {
            let at = node.span.bytes().start;
            let scope = annotation_scopes.get(&at).copied().flatten();
            let available = |id| {
                declaration_positions
                    .get(&id)
                    .is_some_and(|&declaration| declaration < at)
            };
            if matches!(
                node.kind,
                NodeKind::Shared(crate::ast::shared::Command::Annotation {
                    binding: crate::ast::shared::NoteBinding::Member,
                    ..
                })
            ) {
                if let Some((owner, member)) = name.split_once("::") {
                    let owner = names.resolve_available(scope, owner, available)?;
                    return model.note_member(owner, member, labels);
                }
            }
            names
                .resolve_available(scope, name, available)
                .or_else(|| {
                    names
                        .resolve_package(scope, name)
                        .filter(|&id| available(id))
                })
                .map(Into::into)
        },
        &mut diagnostics,
    );
    crate::shared::bind_relationship_notes(
        ast,
        &mut presentation.data_mut().document,
        &relationship_positions,
        &mut diagnostics,
    );
    crate::shared::bind_recent_entity_notes(
        ast,
        &mut presentation.data_mut().document,
        &entity_positions,
        &mut diagnostics,
    );
    for (link, scope, origin) in note_links {
        if let Some(target) = names.resolve(scope, link.target) {
            linked.insert(target);
            link.bind(&mut presentation.data_mut().document, target.into());
        } else {
            diagnostics.push(located(
                origin,
                DiagnosticKind::Resolution,
                "Unknown named note link target",
            ));
        }
    }
    apply_visibility(
        ast.diagram_kind(),
        directives,
        &declarations,
        &mut linked,
        &sectioned_bodies,
        presentation.data_mut(),
        &mut diagnostics,
        |scope, name, position| {
            let available = |id| {
                declaration_positions
                    .get(&id)
                    .is_some_and(|&seen| seen < position)
            };
            names.resolve_available(scope, name, available).or_else(|| {
                names
                    .resolve_package(scope, name)
                    .filter(|&id| available(id))
            })
        },
    );
    for (subject, scope, declaration) in package_layout {
        for (hint, span) in ast
            .expanded
            .layout_comments
            .for_package(ast.expanded, declaration)
        {
            let data = presentation.data_mut();
            let settings = data.package_placement.entry(subject.into()).or_default();
            if let Err(diagnostic) =
                crate::layout_directives::apply_hint(settings, hint, span, |name| {
                    let target = names
                        .resolve_package(scope, name)
                        .filter(|target| !names.enclosures.contains(target))
                        .map_or_else(
                            || {
                                let mut candidates =
                                    names.packages.iter().filter(|((_, key), id)| {
                                        *key == name && !names.enclosures.contains(id)
                                    });
                                let (_, target) = candidates
                                    .next()
                                    .ok_or_else(|| format!("Unknown TALA package target {name}"))?;
                                if candidates.next().is_some() {
                                    return Err(format!("Ambiguous TALA package target {name}"));
                                }
                                Ok(*target)
                            },
                            Ok,
                        )?;
                    if target == subject {
                        return Err(format!("TALA package cannot be near itself ({name})"));
                    }
                    Ok(target.into())
                })
            {
                data.package_layout_diagnostics.push(diagnostic);
            }
        }
    }
    presentation
        .attach(Block::new::<F>(ast.expanded.source.clone(), model).with_diagnostics(diagnostics))
}

struct ScopedNames<'a, Id> {
    elements: HashMap<(Option<Id>, &'a str), Id>,
    packages: HashMap<(Option<Id>, &'a str), Id>,
    package_paths: HashMap<Id, (Option<Id>, String)>,
    enclosures: std::collections::HashSet<Id>,
}

impl<Id> Default for ScopedNames<'_, Id> {
    fn default() -> Self {
        Self {
            elements: HashMap::new(),
            packages: HashMap::new(),
            package_paths: HashMap::new(),
            enclosures: std::collections::HashSet::new(),
        }
    }
}

impl<Id: Copy + Eq + std::hash::Hash> ScopedNames<'_, Id> {
    fn scopes(&self, parent: Option<Id>) -> impl Iterator<Item = Option<Id>> + '_ {
        std::iter::successors(Some(parent), |scope| {
            self.package_paths
                .get(&(*scope)?)
                .map(|(parent, _)| *parent)
        })
    }

    fn package_in(&self, scope: Option<Id>, name: &str) -> Option<Id> {
        self.packages.get(&(scope, name)).copied().or_else(|| {
            let (prefix, local) = name.rsplit_once('.')?;
            let parent = self.package_in(scope, prefix)?;
            self.packages.get(&(Some(parent), local)).copied()
        })
    }

    fn resolve_package(&self, scope: Option<Id>, name: &str) -> Option<Id> {
        self.scopes(scope)
            .find_map(|scope| self.package_in(scope, name))
    }

    fn resolve_enclosure(
        &self,
        scope: Option<Id>,
        name: &str,
        available: impl Fn(Id) -> bool,
    ) -> Option<Id> {
        let eligible = |id| self.enclosures.contains(&id) && available(id);
        self.resolve_package(scope, name)
            .filter(|&id| eligible(id))
            .or_else(|| {
                let mut candidates = self
                    .packages
                    .iter()
                    .filter(|((_, key), id)| *key == name && eligible(**id));
                let (_, id) = candidates.next()?;
                candidates.next().is_none().then_some(*id)
            })
    }

    fn resolve(&self, parent: Option<Id>, name: &str) -> Option<Id> {
        self.resolve_available(parent, name, |_| true)
    }

    fn resolve_available(
        &self,
        parent: Option<Id>,
        name: &str,
        available: impl Fn(Id) -> bool,
    ) -> Option<Id> {
        let eligible_in = |scope, name| {
            self.elements
                .get(&(scope, name))
                .copied()
                .filter(|&id| available(id))
        };
        self.scopes(parent)
            .find_map(|scope| {
                eligible_in(scope, name).or_else(|| {
                    let (prefix, local) = name.rsplit_once('.')?;
                    let package = self.package_in(scope, prefix)?;
                    eligible_in(Some(package), local)
                })
            })
            .or_else(|| {
                // Keep the existing unqualified spelling usable when it identifies
                // exactly one available declaration across packages.
                let mut candidates = self
                    .elements
                    .iter()
                    .filter(|((_, key), id)| *key == name && available(**id));
                let (_, id) = candidates.next()?;
                candidates.next().is_none().then_some(*id)
            })
    }

    fn inline_target<'a>(&self, scope: Option<Id>, name: &'a str) -> Option<(Option<Id>, &'a str)> {
        if self.elements.contains_key(&(scope, name)) {
            return Some((scope, name));
        }
        let Some((prefix, local)) = name.rsplit_once('.') else {
            // An unqualified clause introduces a local target even when an
            // enclosing package contains a classifier with the same name.
            return Some((scope, name));
        };
        let package = self
            .package_in(None, prefix)
            .or_else(|| self.package_in(scope, prefix))?;
        Some((Some(package), local))
    }

    fn qualify(&self, parent: Option<Id>, name: &str) -> String {
        parent
            .and_then(|id| self.package_paths.get(&id))
            .map_or_else(|| name.to_owned(), |(_, scope)| format!("{scope}.{name}"))
    }
}

struct PendingRelation<'a, Id> {
    left: &'a str,
    declared_source: Option<Id>,
    right: &'a str,
    arrow: &'a str,
    implicit_kind: Option<DeclarationKind>,
    multiplicities: [Option<&'a str>; 2],
    members: [Option<&'a str>; 2],
    right_member_label: Option<&'a str>,
    color: Option<&'a str>,
    label: Option<&'a str>,
    origin: &'a Origin,
    span: &'a ExpansionSpan,
    context: RelationContext<Id>,
}

struct RelationContext<Id> {
    parent: Option<Id>,
    group: Option<Origin>,
}

struct ViewDeclaration<'a, Id> {
    id: Id,
    kind: DeclarationKind,
    name: &'a str,
    qualified: String,
    roles: &'a [String],
    method_stereotypes: &'a [String],
    parent: Option<Id>,
}

struct ViewDirective<'a, Id> {
    show: bool,
    selector: Selector<'a>,
    origin: &'a Origin,
    position: usize,
    package: String,
    scope: Option<Id>,
}

fn apply_visibility<Id: Copy + Eq + std::hash::Hash + Into<UmlNodeKey>>(
    family: DiagramKind,
    directives: Vec<ViewDirective<'_, Id>>,
    declarations: &[ViewDeclaration<'_, Id>],
    linked: &mut std::collections::HashSet<Id>,
    sectioned_bodies: &std::collections::HashSet<Id>,
    view: &mut diagrs_core::UmlPresentation,
    diagnostics: &mut Vec<Diagnostic>,
    resolve_name: impl Fn(Option<Id>, &str, usize) -> Option<Id>,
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
    for ViewDirective {
        show,
        selector,
        origin,
        position,
        package,
        scope,
    } in directives
    {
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
            Selector::Portion { target, portion }
                if family == DiagramKind::Class && visibility::circle_portion(portion) =>
            {
                let (scope_target, last_word) = target
                    .rsplit_once(char::is_whitespace)
                    .unwrap_or(("", target));
                let target = if last_word.eq_ignore_ascii_case("empty") {
                    scope_target.trim_end()
                } else {
                    target
                };
                let kind = match target.to_ascii_lowercase().as_str() {
                    "class" => Some(DeclarationKind::Class),
                    "abstract" => Some(DeclarationKind::AbstractClass),
                    "interface" => Some(DeclarationKind::Interface),
                    "enum" => Some(DeclarationKind::Enum),
                    "object" => Some(DeclarationKind::Object),
                    _ => None,
                };
                let role = visibility::role(target);
                let named = if target.is_empty() || kind.is_some() || role.is_some() {
                    None
                } else {
                    let Some(name) = visibility::portion_name(target) else {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Unsupported,
                            "Unsupported Class circle portion selector",
                        ));
                        continue;
                    };
                    let Some(id) = resolve_name(scope, name, position) else {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Resolution,
                            "Unknown Class circle portion selector",
                        ));
                        continue;
                    };
                    Some(id)
                };
                for decl in declarations {
                    let key = decl.id.into();
                    if !matches!(key, UmlNodeKey::Element(_))
                        || scope.is_some_and(|scope| decl.parent != Some(scope))
                    {
                        continue;
                    }
                    let selected = target.is_empty()
                        || kind.is_some_and(|kind| decl.kind == kind)
                        || role.is_some_and(|role| decl.roles.iter().any(|label| label == role))
                        || named == Some(decl.id);
                    if selected {
                        if show {
                            view.hidden_class_spots.remove(&key);
                        } else {
                            view.hidden_class_spots.insert(key);
                        }
                    }
                }
            }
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
            Selector::Portion { target, portion }
                if family == DiagramKind::Class
                    && (portion.eq_ignore_ascii_case("method")
                        || portion.eq_ignore_ascii_case("methods")) =>
            {
                let (scope_target, last_word) = target
                    .rsplit_once(char::is_whitespace)
                    .unwrap_or(("", target));
                let empty = last_word.eq_ignore_ascii_case("empty");
                let target = if empty {
                    scope_target.trim_end()
                } else {
                    target
                };
                let role = visibility::raw_role(target);
                let name = visibility::portion_name(target);
                let kind = match target.to_ascii_lowercase().as_str() {
                    "class" => Some(DeclarationKind::Class),
                    "abstract" => Some(DeclarationKind::AbstractClass),
                    "interface" => Some(DeclarationKind::Interface),
                    "enum" => Some(DeclarationKind::Enum),
                    "object" => Some(DeclarationKind::Object),
                    _ => None,
                };
                let access_modifier = ["public", "private", "protected", "package"]
                    .iter()
                    .any(|keyword| target.eq_ignore_ascii_case(keyword));
                if (!target.is_empty() && name.is_none() && role.is_none())
                    || (access_modifier && !empty)
                {
                    diagnostics.push(located(
                        origin,
                        DiagnosticKind::Unsupported,
                        "Unsupported Class method portion selector",
                    ));
                    continue;
                }
                if empty {
                    // The view creates no band for an empty method compartment.
                    continue;
                }
                let kind_selector = visibility::is_classifier_kind(target, false)
                    || ["dataclass", "record"]
                        .iter()
                        .any(|keyword| target.eq_ignore_ascii_case(keyword));
                for decl in declarations {
                    let key = decl.id.into();
                    if !matches!(key, UmlNodeKey::Element(_))
                        || scope.is_some_and(|scope| decl.parent != Some(scope))
                        // Java renders the whole sectioned body while fields are visible.
                        || sectioned_bodies.contains(&decl.id)
                    {
                        continue;
                    }
                    // Java compares a named method selector with the simple
                    // entity ID, including when a display label is authored.
                    let selected = target.is_empty()
                        || if kind_selector {
                            kind == Some(decl.kind)
                        } else if let Some(role) = role {
                            decl.method_stereotypes.iter().any(|label| label == role)
                        } else {
                            name == decl.name.rsplit('.').next()
                        };
                    if selected {
                        if show {
                            view.hidden_class_methods.remove(&key);
                        } else {
                            view.hidden_class_methods.insert(key);
                        }
                    }
                }
            }
            Selector::Portion { target, portion }
                if family == DiagramKind::Class
                    && !show
                    && target.eq_ignore_ascii_case("empty")
                    && portion.eq_ignore_ascii_case("members") =>
            {
                // The Class presenter only creates bands for populated compartments.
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
    Bidirectional,
    DottedDirected,
    Generalization,
    Realization,
    Composition { navigable: bool },
    Aggregation { navigable: bool },
    EntityRelationship(Option<class::Cardinality>, Option<class::Cardinality>),
}

impl ArrowKind {
    fn has_class_ending(self) -> bool {
        matches!(
            self,
            Self::Composition { .. } | Self::Aggregation { .. } | Self::EntityRelationship(..)
        )
    }
}

pub(super) fn class_relation_evidence(arrow: &str, has_multiplicity: bool) -> bool {
    crate::styles::connector::ConnectorStyle::from_token(arrow, None)
        .and_then(|(bare, _)| {
            (!bare.contains('~'))
                .then(|| arrow_kind(&bare, DiagramKind::Class))
                .flatten()
        })
        .is_some_and(|(kind, _, _)| has_multiplicity || kind.has_class_ending())
}

fn arrow_kind(token: &str, family: DiagramKind) -> Option<(ArrowKind, bool, Option<Direction>)> {
    use ArrowKind::*;
    let classified = matches!(family, DiagramKind::Class | DiagramKind::Object)
        .then(|| class_endings(token, family == DiagramKind::Object))
        .flatten();
    let (body, reverse, head) = if let Some((body, reverse, _)) = classified {
        (body, reverse, "")
    } else if let Some(body) = token
        .strip_prefix('<')
        .and_then(|body| body.strip_suffix('>'))
        .filter(|_| family == DiagramKind::Class)
    {
        (body, false, "<>")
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
        if (word.len() == remainder.len()
            && !matches!(classified, Some((_, _, EntityRelationship(..)))))
            || body.len() == remainder.len()
        {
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
        ("-", "<>") => Bidirectional,
        ("-", "|") => Generalization,
        (".", "|") => Realization,
        _ => return None,
    };
    Some((kind, reverse, direction))
}

fn class_endings(token: &str, object: bool) -> Option<(&str, bool, ArrowKind)> {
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
    ['*', 'o'].into_iter().find_map(|end| {
        let (body, reverse, navigable) = if let Some(body) = token.strip_prefix(end) {
            // Sequence circle arrows can have the same spelling. Combined
            // diamond and navigation markers are supported in Object only.
            let shaft = object.then(|| body.strip_suffix('>')).flatten();
            (shaft.unwrap_or(body), false, shaft.is_some())
        } else {
            let body = token.strip_suffix(end)?;
            let shaft = object.then(|| body.strip_prefix('<')).flatten();
            (shaft.unwrap_or(body), true, shaft.is_some())
        };
        let kind = if end == '*' {
            ArrowKind::Composition { navigable }
        } else {
            ArrowKind::Aggregation { navigable }
        };
        Some((body, reverse, kind))
    })
}

struct RelationEnds<'a> {
    multiplicities: [Option<&'a str>; 2],
    members: [Option<&'a str>; 2],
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

    fn add_enclosure(
        &mut self,
        _kind: class::EnclosureKind,
        _name: &str,
        _alias: Option<&str>,
        _parent: Option<Self::Id>,
        _origin: &Origin,
    ) -> Option<Self::Id> {
        None
    }

    fn set_stereotypes(&mut self, _owner: Self::Id, _stereotypes: &[String]) {}

    fn set_spot(&mut self, _owner: Self::Id, _spot: class::Spot) {}

    fn add_member(
        &mut self,
        _owner: Self::Id,
        _command: &Command,
        _origin: &Origin,
    ) -> Option<class::MemberId> {
        None
    }

    fn note_member(
        &self,
        _owner: Self::Id,
        _member: &str,
        _labels: &diagrs_core::UmlPresentation,
    ) -> Option<UmlNodeKey> {
        None
    }

    fn supports_member_endpoint(&self, _owner: Self::Id) -> bool {
        false
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        _ends: RelationEnds<'_>,
        origin: &Origin,
    ) -> Option<usize>;
}

fn class_enclosure(kind: DeclarationKind) -> Option<class::EnclosureKind> {
    match kind {
        DeclarationKind::Database => Some(class::EnclosureKind::Database),
        DeclarationKind::Node => Some(class::EnclosureKind::Node),
        DeclarationKind::Rectangle => Some(class::EnclosureKind::Rectangle),
        DeclarationKind::Component => Some(class::EnclosureKind::Component),
        _ => None,
    }
}

use class::Endpoint as ClassItem;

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
            DeclarationKind::Component => class::ClassifierKind::Component,
            DeclarationKind::Rectangle => class::ClassifierKind::Rectangle,
            DeclarationKind::Queue => class::ClassifierKind::Queue,
            DeclarationKind::State => class::ClassifierKind::State,
            DeclarationKind::Agent => class::ClassifierKind::Agent,
            DeclarationKind::Action => class::ClassifierKind::Action,
            DeclarationKind::Database => class::ClassifierKind::Database,
            DeclarationKind::Node => class::ClassifierKind::Node,
            DeclarationKind::Object => class::ClassifierKind::Object,
            DeclarationKind::Map => class::ClassifierKind::Map,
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

    fn add_enclosure(
        &mut self,
        kind: class::EnclosureKind,
        name: &str,
        alias: Option<&str>,
        parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id> {
        let parent = match parent {
            Some(ClassItem::Package(id)) => Some(id),
            None => None,
            Some(ClassItem::Classifier(_)) => return None,
        };
        self.add_package_with_enclosure(
            name.into(),
            alias.map(str::to_owned),
            parent,
            Some(kind),
            origin.clone(),
        )
        .map(ClassItem::Package)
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

    fn add_member(
        &mut self,
        owner: Self::Id,
        command: &Command,
        origin: &Origin,
    ) -> Option<class::MemberId> {
        let ClassItem::Classifier(owner) = owner else {
            return None;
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
                visibility,
                stereotypes,
            } => (
                self.add_attribute(
                    owner,
                    name.clone(),
                    type_name.clone(),
                    *visibility,
                    origin.clone(),
                ),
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
            Command::Separator { rule, caption } => (
                self.add_member(
                    owner,
                    class::MemberKind::Separator,
                    caption.clone(),
                    None,
                    origin.clone(),
                ),
                class::MemberDetails {
                    section_rule: *rule,
                    ..Default::default()
                },
            ),
            Command::TextRow { text } => (
                self.add_member(
                    owner,
                    class::MemberKind::TextRow,
                    text.clone(),
                    None,
                    origin.clone(),
                ),
                Default::default(),
            ),
            Command::Field { name, value, text } => (
                self.add_member(
                    owner,
                    if name.is_empty() {
                        class::MemberKind::TextRow
                    } else {
                        class::MemberKind::ObjectField
                    },
                    text.as_deref()
                        .filter(|_| name.is_empty())
                        .unwrap_or(name)
                        .to_owned(),
                    None,
                    origin.clone(),
                ),
                class::MemberDetails {
                    value: (!name.is_empty()).then(|| value.clone()),
                    ..Default::default()
                },
            ),
            Command::MapEntry { key, value } => (
                self.add_member(
                    owner,
                    class::MemberKind::MapEntry,
                    key.clone(),
                    None,
                    origin.clone(),
                ),
                class::MemberDetails {
                    value: Some(value.clone()),
                    ..Default::default()
                },
            ),
            _ => unreachable!("class member"),
        };
        if let Some(member) = member {
            self.set_member_details(member, details);
        }
        member
    }

    fn note_member(
        &self,
        owner: Self::Id,
        target: &str,
        labels: &diagrs_core::UmlPresentation,
    ) -> Option<UmlNodeKey> {
        let ClassItem::Classifier(owner) = owner else {
            return None;
        };
        let signature = target
            .split_once('(')
            .and_then(|(name, params)| Some((name.trim(), params.strip_suffix(')')?)));
        let member = self
            .members_of(owner)
            .find(|member| {
                let Some((name, params)) = signature else {
                    return member.name == target;
                };
                if member.kind != class::MemberKind::Operation || member.name != name {
                    return false;
                }
                let mut authored = params
                    .split(',')
                    .map(str::trim)
                    .filter(|param| !param.is_empty());
                member.parameters.iter().all(|parameter| {
                    authored.next().is_some_and(|param| {
                        let mut parts = param.split_whitespace();
                        param == parameter.type_name
                            || parts.next() == Some(parameter.type_name.as_str())
                                && parts.next() == Some(parameter.name.as_str())
                                && parts.next().is_none()
                            || param.split_once(':').is_some_and(|(name, ty)| {
                                name.trim() == parameter.name && ty.trim() == parameter.type_name
                            })
                    })
                }) && authored.next().is_none()
            })
            .or_else(|| {
                // Prose member notes use the last matching display prefix in
                // PlantUML, including rows whose prefix is styled with Creole.
                self.members_of(owner)
                    .filter(|member| member.kind == class::MemberKind::TextRow)
                    .filter(|member| {
                        let matches_prefix = |row: &str| row.starts_with(target);
                        matches_prefix(&member.name)
                            || labels
                                .member_label(member.id.index())
                                .or_else(|| labels.label(&member.origin, &member.name))
                                .is_some_and(|label| matches_prefix(&label.plain_text()))
                    })
                    .last()
            })?;
        Some(UmlNodeKey::Member(member.id.index()))
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        ends: RelationEnds<'_>,
        origin: &Origin,
    ) -> Option<usize> {
        use class::RelationKind::*;
        let multiplicities = ends.multiplicities;
        let key = self.link_count();
        let (ClassItem::Classifier(from), ClassItem::Classifier(to)) = (from, to) else {
            if multiplicities.iter().any(Option::is_some)
                || ends.members.iter().any(Option::is_some)
            {
                return None;
            }
            let kind = match kind {
                ArrowKind::Solid => Association,
                ArrowKind::Directed | ArrowKind::DottedDirected => DirectedAssociation,
                ArrowKind::Bidirectional => BidirectionalAssociation,
                _ => return None,
            };
            self.add_enclosure_relation(kind, from, to, label.map(str::to_owned), origin.clone())?;
            return Some(key);
        };
        for (owner, member) in [from, to].into_iter().zip(ends.members) {
            if member.is_some() && !self.supports_member_endpoint(ClassItem::Classifier(owner)) {
                return None;
            }
        }
        let (kind, from_cardinality, to_cardinality) = match kind {
            ArrowKind::Solid => (Association, None, None),
            ArrowKind::Directed | ArrowKind::DottedDirected => (DirectedAssociation, None, None),
            ArrowKind::Bidirectional => (BidirectionalAssociation, None, None),
            ArrowKind::Generalization => (Inheritance, None, None),
            ArrowKind::Realization => (Realization, None, None),
            ArrowKind::Composition { navigable: false } => (Composition, None, None),
            ArrowKind::Aggregation { navigable: false } => (Aggregation, None, None),
            ArrowKind::Composition { navigable: true }
            | ArrowKind::Aggregation { navigable: true } => return None,
            ArrowKind::EntityRelationship(from, to) => (EntityRelationship, from, to),
        };
        let id = self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())?;
        if from_cardinality.is_some()
            || to_cardinality.is_some()
            || multiplicities.iter().any(Option::is_some)
            || ends.members.iter().any(Option::is_some)
        {
            self.set_relation_details(
                id,
                class::RelationDetails {
                    from: class::EndpointDetails {
                        multiplicity: multiplicities[0].map(str::to_owned),
                        cardinality: from_cardinality,
                        member: ends.members[0].map(str::to_owned),
                    },
                    to: class::EndpointDetails {
                        multiplicity: multiplicities[1].map(str::to_owned),
                        cardinality: to_cardinality,
                        member: ends.members[1].map(str::to_owned),
                    },
                },
            );
        }
        Some(key)
    }

    fn supports_member_endpoint(&self, owner: Self::Id) -> bool {
        matches!(owner, ClassItem::Classifier(id)
            if self.graph().element(id).is_some_and(|element| element.kind == class::ClassifierKind::Map))
    }
}

impl UmlModel for object::Model {
    type Id = object::ObjectId;

    fn add_element(
        &mut self,
        kind: DeclarationKind,
        name: &str,
        alias: Option<&str>,
        parent: Option<Self::Id>,
        origin: &Origin,
    ) -> Option<Self::Id> {
        let alias = alias.map(str::to_owned);
        if kind == DeclarationKind::Package {
            return self.add_package(name.into(), alias, parent, origin.clone());
        }
        match parent {
            Some(parent) => self.add_object_in(name.into(), alias, parent, origin.clone()),
            None => Some(self.add_object(name.into(), alias, origin.clone())),
        }
    }

    fn add_member(
        &mut self,
        owner: Self::Id,
        command: &Command,
        origin: &Origin,
    ) -> Option<class::MemberId> {
        let Command::Field { name, value, text } = command else {
            unreachable!("object field");
        };
        self.add_field_with_text(
            owner,
            name.clone(),
            value.clone(),
            text.clone(),
            origin.clone(),
        );
        None
    }

    fn add_relation(
        &mut self,
        kind: ArrowKind,
        from: Self::Id,
        to: Self::Id,
        label: Option<&str>,
        ends: RelationEnds<'_>,
        origin: &Origin,
    ) -> Option<usize> {
        use object::RelationKind::*;
        let kind = match kind {
            ArrowKind::Solid => Link,
            ArrowKind::Directed | ArrowKind::DottedDirected => DirectedLink,
            ArrowKind::Composition { navigable: false } => Composition,
            ArrowKind::Composition { navigable: true } => DirectedComposition,
            ArrowKind::Aggregation { navigable: false } => Aggregation,
            ArrowKind::Aggregation { navigable: true } => DirectedAggregation,
            _ => return None,
        };
        let id = self.add_relation(kind, from, to, label.map(str::to_owned), origin.clone())?;
        self.set_multiplicities(
            id,
            ends.multiplicities.map(|label| label.map(str::to_owned)),
        );
        self.set_endpoint_members(id, ends.members.map(|member| member.map(str::to_owned)));
        Some(id.index())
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
        _ends: RelationEnds<'_>,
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
        _ends: RelationEnds<'_>,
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
