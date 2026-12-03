use std::collections::{HashMap, HashSet};

use diagrs_behavioral::state::{
    Description, Endpoint, Model, State, StateId, StateMachine, Transition,
};
use diagrs_core::{Block, Diagnostic, DiagnosticKind, Direction, Styled};

use super::{declaration, identifier, keyword, located, nonempty, quoted};
use crate::ast::{Ast, NodeKind};

#[derive(Debug, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    State {
        name: String,
        alias: Option<String>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        stereotypes: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        composite: bool,
    },
    Close,
    Description {
        state: String,
        text: String,
    },
    Transition {
        from: String,
        to: String,
        arrow: String,
        #[serde(skip)]
        direction: Option<Direction>,
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        event: Option<String>,
        guard: Option<String>,
        action: Option<String>,
    },
}

fn state_declaration(line: &str) -> Option<&str> {
    declaration(line, "state").or_else(|| {
        // The shared matcher leaves "state is ..." to Timing unless "is" is a State alias.
        let rest = keyword(line, "state")?;
        let label = keyword(keyword(rest, "is")?, "as")?;
        label.starts_with('"').then_some(rest)
    })
}

pub(super) fn recognizes(line: &str) -> bool {
    if state_declaration(line).is_some() {
        return true;
    }
    let ends = line.split_once(':').map_or(line, |(ends, _)| ends);
    arrow(ends).is_some_and(|(left, right, _, _)| {
        left == "[*]" || right.split_whitespace().next() == Some("[*]")
    })
}

pub(crate) fn parse(line: &str) -> Option<Command> {
    if line == "}" {
        return Some(Command::Close);
    }
    if let Some(rest) = state_declaration(line) {
        let composite = rest.ends_with('{');
        let rest = rest.strip_suffix('{').unwrap_or(rest).trim_end();
        let (first, tail) = crate::ast::name_token(rest).ok()?;
        let (name, alias, tail) = if rest.starts_with('"') {
            if let Some(remainder) = keyword(tail, "as") {
                let (alias, tail) = crate::ast::name_token(remainder).ok()?;
                (first, Some(identifier(alias)?), tail)
            } else {
                (first, None, tail)
            }
        } else {
            let id = identifier(first)?;
            if let Some(remainder) = keyword(tail, "as") {
                let (name, tail) = quoted(remainder)?;
                (name, Some(id), tail)
            } else {
                (id, None, tail)
            }
        };
        let (stereotypes, color, tail) = crate::styles::declaration_adornments(tail)?;
        if !tail.is_empty() {
            return None;
        }
        return Some(Command::State {
            name: name.to_owned(),
            alias: alias.map(str::to_owned),
            stereotypes: stereotypes
                .into_iter()
                .map(|role| role.trim().to_owned())
                .collect(),
            color,
            composite,
        });
    }
    let (ends, label) = line.split_once(':').unwrap_or((line, ""));
    let Some((left, right, token, direction)) = arrow(ends) else {
        return description(line).map(|(state, text)| Command::Description {
            state: state.to_owned(),
            text: text.to_owned(),
        });
    };
    let (right, suffix) = right.split_once(char::is_whitespace).unwrap_or((right, ""));
    let (color, remainder) = crate::styles::connector::split_suffix(suffix.trim());
    if !remainder.is_empty() {
        return None;
    }
    let reverse = token.starts_with('<');
    let (from, to) = if reverse {
        (right, left)
    } else {
        (left, right)
    };
    for endpoint in [from, to] {
        if endpoint != "[*]" {
            identifier(endpoint)?;
        }
    }
    if from == "[*]" && to == "[*]" {
        return None;
    }
    let (trigger, action) = split_transition_label(label, '/')
        .map_or((label, None), |(trigger, action)| {
            (trigger, nonempty(action).map(str::to_owned))
        });
    let (event, guard) = if let Some((event, guard)) = split_transition_label(trigger, '[') {
        (
            event,
            Some(nonempty(guard.trim_end().strip_suffix(']')?)?.to_owned()),
        )
    } else {
        (trigger, None)
    };
    Some(Command::Transition {
        from: from.to_owned(),
        to: to.to_owned(),
        arrow: token.to_owned(),
        direction,
        color: color.map(str::to_owned),
        event: nonempty(event).map(str::to_owned),
        guard,
        action,
    })
}

pub(crate) fn description(line: &str) -> Option<(&str, &str)> {
    let (state, text) = if line.starts_with('"') {
        let (state, tail) = quoted(line)?;
        (state, tail.strip_prefix(':')?)
    } else {
        let (state, text) = line.split_once(':')?;
        (identifier(state.trim_end())?, text)
    };
    Some((state, text.trim_start()))
}

fn split_transition_label(label: &str, delimiter: char) -> Option<(&str, &str)> {
    let mut remaining = label;
    loop {
        let link = remaining.find("[[").and_then(|start| {
            let end = remaining[start + 2..].find("]]")?;
            Some((start, start + end + 4))
        });
        let before_link = link.map_or(remaining, |(start, _)| &remaining[..start]);
        if let Some(offset) = before_link.find(delimiter) {
            let offset = label.len() - remaining.len() + offset;
            return Some((&label[..offset], &label[offset + delimiter.len_utf8()..]));
        }
        remaining = &remaining[link?.1..];
    }
}

fn arrow(ends: &str) -> Option<(&str, &str, &str, Option<Direction>)> {
    let start = if ends.starts_with("[*]") {
        3
    } else {
        ends.find(|ch: char| ch.is_whitespace() || matches!(ch, '<' | '-'))?
    };
    let left = &ends[..start];
    let (token, right) = crate::styles::connector::state_token(ends[start..].trim_start());
    let (bare, _) = crate::styles::connector::ConnectorStyle::from_token(token, None)?;
    let reverse = bare.starts_with('<');
    let shaft = bare.strip_prefix('<').or_else(|| bare.strip_suffix('>'))?;
    let before = shaft.trim_start_matches('-');
    let hint = before.trim_end_matches('-');
    let direction = if hint.is_empty() {
        (!shaft.is_empty()).then_some(None)?
    } else {
        // A State transition requires a shaft next to its semantic source.
        if (!reverse && !shaft.starts_with('-')) || (reverse && !shaft.ends_with('-')) {
            return None;
        }
        Some(match hint.to_ascii_lowercase().as_str() {
            "le" => Direction::Left,
            "ri" => Direction::Right,
            "do" => Direction::Down,
            _ => crate::ast::direction_hint(hint)?,
        })
    };
    Some((left, right, token, direction))
}

pub(super) fn lower(ast: &Ast<'_>, diagnostics: &mut Vec<Diagnostic>) -> Block {
    let mut model = Model::default();
    let mut presentation = crate::uml_presentation::Source::new(ast, "statediagram");
    presentation.data_mut().conventional_layout = Some(crate::ast::conventional_layout(ast));
    let mut names = HashMap::new();
    let mut scopes = Vec::<StateId>::new();
    let mut references = Vec::new();
    let mut annotation_scopes = HashMap::new();
    let mut relationship_positions = std::collections::BTreeMap::new();
    let mut entity_positions = std::collections::BTreeMap::new();
    let mut declaration_fills = HashMap::new();
    let mut endpoint_fills = HashMap::new();
    let mut opaque = 0;
    let mut visibility = Vec::new();
    let mut hide_empty_description = None;
    let mut state_roles = HashMap::new();
    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        if opaque > 0 {
            let line = ast.expanded.text().slice(&node.span).unwrap();
            opaque += i32::from(line.ends_with('{')) - i32::from(line == "}");
            continue;
        }
        let parent = scopes.last().copied();
        match &node.kind {
            NodeKind::State(Command::State {
                name,
                alias,
                stereotypes,
                color,
                composite,
            }) => {
                let key = (parent, alias.as_deref().unwrap_or(name).to_owned());
                let id = StateId(model.states.len());
                let fresh =
                    if let std::collections::hash_map::Entry::Vacant(slot) = names.entry(key) {
                        slot.insert(id);
                        entity_positions.insert(
                            node.span.bytes().start,
                            diagrs_core::UmlNodeKey::Element(id.0),
                        );
                        state_roles.insert(id, stereotypes.as_slice());
                        presentation.label(&node.span, name, name, false);
                        if let Err(diagnostic) = presentation.declaration(
                            &node.span,
                            "state",
                            stereotypes,
                            color.as_deref(),
                            false,
                            *composite,
                        ) {
                            diagnostics.push(diagnostic);
                        }
                        if presentation.has_inline_fill(origin) {
                            declaration_fills.insert(id, node.span.bytes().start);
                        }
                        model.states.push(State {
                            name: name.clone(),
                            alias: alias.clone(),
                            parent,
                            implicit: false,
                            origin: origin.clone(),
                            descriptions: Vec::new(),
                        });
                        true
                    } else {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Unsupported,
                            "Repeated state declaration",
                        ));
                        false
                    };
                if *composite {
                    if fresh {
                        scopes.push(id);
                    } else {
                        opaque = 1;
                    }
                }
            }
            NodeKind::Shared(crate::ast::shared::Command::Visibility {
                show,
                selector,
                entity_only,
            }) => {
                let mut words = selector.split_whitespace();
                if !entity_only
                    && words
                        .next()
                        .is_some_and(|word| word.eq_ignore_ascii_case("empty"))
                    && words
                        .next()
                        .is_some_and(|word| word.eq_ignore_ascii_case("description"))
                    && words.next().is_none()
                {
                    hide_empty_description = Some(Styled {
                        value: !show,
                        origin: origin.clone(),
                    });
                } else {
                    visibility.push((
                        *show,
                        crate::visibility::Selector::parse(selector, *entity_only),
                        origin,
                    ));
                }
            }
            NodeKind::Shared(crate::ast::shared::Command::Annotation { .. }) => {
                annotation_scopes.insert(node.span.bytes().start, parent);
            }
            NodeKind::State(Command::Close) => {
                if scopes.pop().is_none() {
                    diagnostics.push(located(
                        origin,
                        DiagnosticKind::Syntax,
                        "Unexpected state closing brace",
                    ));
                }
            }
            NodeKind::State(
                command @ (Command::Transition { .. } | Command::Description { .. }),
            ) => {
                references.push((parent, command, origin, &node.span));
            }
            NodeKind::Recovery { .. }
                if ast
                    .expanded
                    .text()
                    .slice(&node.span)
                    .unwrap()
                    .ends_with('{') =>
            {
                opaque = 1;
            }
            _ => {}
        }
    }
    for id in scopes {
        diagnostics.push(located(
            &model.states[id.0].origin,
            DiagnosticKind::Syntax,
            "Unclosed composite state",
        ));
    }

    // Transitions and descriptions can introduce implicit states. An explicit name
    // declared anywhere in the block takes precedence over an implicit one.
    let mut declared_elsewhere = HashSet::new();
    for (_, name) in names.keys() {
        declared_elsewhere.insert(name.clone());
    }
    for (scope, command, origin, span) in references {
        let mut resolve = |name: &str| {
            let key = (scope, name.to_owned());
            if let Some(id) = names.get(&key) {
                return Some(*id);
            }
            if declared_elsewhere.contains(name) {
                diagnostics.push(located(
                    origin,
                    DiagnosticKind::Resolution,
                    format!("State {name} has a different composite scope"),
                ));
                return None;
            }
            let id = StateId(model.states.len());
            declared_elsewhere.insert(name.to_owned());
            names.insert(key, id);
            entity_positions.insert(span.bytes().start, diagrs_core::UmlNodeKey::Element(id.0));
            model.states.push(State {
                name: name.to_owned(),
                alias: None,
                parent: scope,
                implicit: true,
                origin: origin.clone(),
                descriptions: Vec::new(),
            });
            presentation
                .declaration(span, "state", &[], None, false, false)
                .expect("an implicit State declaration has no inline color");
            Some(id)
        };
        let (from, to, arrow, direction, color, event, guard, action) = match command {
            Command::Description { state, text } => {
                if let Some(id) = resolve(state) {
                    model.states[id.0].descriptions.push(Description {
                        text: text.clone(),
                        origin: origin.clone(),
                    });
                    presentation.label(span, text, text, true);
                }
                continue;
            }
            Command::Transition {
                from,
                to,
                arrow,
                direction,
                color,
                event,
                guard,
                action,
            } => (from, to, arrow, direction, color, event, guard, action),
            _ => unreachable!(),
        };
        let from = if from == "[*]" {
            Some(Endpoint::Initial(scope))
        } else {
            resolve(from).map(Endpoint::State)
        };
        let to = if to == "[*]" {
            Some(Endpoint::Final(scope))
        } else {
            resolve(to).map(Endpoint::State)
        };
        if let (Some(from), Some(to)) = (from, to) {
            let transition = Transition {
                from,
                to,
                event: event.clone(),
                guard: guard.clone(),
                action: action.clone(),
                direction: *direction,
                origin: origin.clone(),
            };
            let raw = ast.expanded.text().slice(span).unwrap();
            if let Some((_, label)) = raw.split_once(':') {
                presentation.label(span, label.trim(), &transition.label(), true);
            }
            let (bare, style) = crate::styles::connector::ConnectorStyle::from_token(arrow, None)
                .expect("validated State connector");
            if let Some(color) = color {
                let Some(value) = crate::styles::rgb(color) else {
                    diagnostics.push(located(
                        origin,
                        DiagnosticKind::Unsupported,
                        "Unsupported State endpoint color",
                    ));
                    continue;
                };
                // The suffix belongs to the endpoint written on the right,
                // even in the reverse form of the transition.
                let endpoint = if arrow.starts_with('<') { from } else { to };
                let earlier_than_declaration = match endpoint {
                    Endpoint::State(id) => declaration_fills
                        .get(&id)
                        .is_some_and(|&offset| offset > span.bytes().start),
                    _ => false,
                };
                if !earlier_than_declaration {
                    endpoint_fills.insert(
                        endpoint,
                        diagrs_core::Styled {
                            value,
                            origin: origin.clone(),
                        },
                    );
                }
            }
            presentation.connector(span, &style);
            let sideways = presentation.sideways();
            let length = crate::ast::shaft_length(&bare);
            // The reverse spelling defaults to a leftward step regardless of
            // shaft length. The endpoints are already in semantic order.
            let track_hint = direction.or_else(|| bare.starts_with('<').then_some(Direction::Left));
            let mut track = crate::ast::link_track(length, track_hint, sideways, false);
            if matches!(direction, Some(Direction::Up | Direction::Down)) {
                track.min_ranks = track.min_ranks.max(1);
            }
            presentation
                .data_mut()
                .relation_tracks
                .insert(model.transitions.len(), track);
            if let Some(direction) = direction {
                let direction = crate::ast::placement_direction(*direction, sideways, false);
                presentation
                    .data_mut()
                    .relation_directions
                    .insert(model.transitions.len(), direction);
            }
            relationship_positions.insert(span.bytes().start, model.transitions.len());
            model.transitions.push(transition);
        }
    }
    if let [transition] = model.transitions.as_slice() {
        if transition.direction.is_some() && transition.from != transition.to {
            // The lone hint supplies the overall orientation in State presentation.
            if let Some(track) = presentation.data_mut().relation_tracks.get_mut(&0) {
                track.min_ranks = track.min_ranks.max(1);
            }
        }
    }
    let mut hidden_states = HashSet::new();
    if !visibility.is_empty() {
        use crate::visibility::{self, Selector};
        let mut linked = HashSet::new();
        for edge in &model.transitions {
            for endpoint in [edge.from, edge.to] {
                if let Endpoint::State(id) = endpoint {
                    linked.insert(id);
                }
            }
        }
        for (index, state) in model.states.iter().enumerate().rev() {
            if linked.contains(&StateId(index)) {
                linked.extend(state.parent);
            }
        }
        let view = presentation.data_mut();
        let mut stereotype_portion = false;
        for (show, selector, origin) in visibility {
            match selector {
                Selector::Portion { target, portion }
                    if target.is_empty()
                        || visibility::role(target).is_some()
                        || visibility::portion_name(target).is_some() =>
                {
                    stereotype_portion |= visibility::stereotype_portion(portion);
                }
                Selector::Portion { .. } | Selector::Unsupported => diagnostics.push(located(
                    origin,
                    DiagnosticKind::Unsupported,
                    "Unsupported State visibility selector",
                )),
                Selector::Tag => {}
                selector => {
                    for (index, state) in model.states.iter().enumerate() {
                        let name = state.alias.as_deref().unwrap_or(&state.name);
                        let roles = state_roles
                            .get(&StateId(index))
                            .copied()
                            .unwrap_or_default();
                        if selector.entity_matches(name, roles, linked.contains(&StateId(index))) {
                            if show {
                                hidden_states.remove(&StateId(index));
                            } else {
                                hidden_states.insert(StateId(index));
                            }
                        }
                    }
                }
            }
        }
        if stereotype_portion {
            view.stereotypes.clear();
        }
    }
    presentation.annotations(
        |node, name| {
            let name = name.to_owned();
            let mut scope = annotation_scopes
                .get(&node.span.bytes().start)
                .copied()
                .flatten();
            loop {
                if let Some(id) = names.get(&(scope, name.clone())) {
                    return Some(diagrs_core::UmlNodeKey::Element(id.0));
                }
                scope = model.states.get(scope?.0)?.parent;
            }
        },
        diagnostics,
    );
    crate::shared::bind_relationship_notes(
        ast,
        &mut presentation.data_mut().document,
        &relationship_positions,
        diagnostics,
    );
    crate::shared::bind_recent_entity_notes(
        ast,
        &mut presentation.data_mut().document,
        &entity_positions,
        diagnostics,
    );
    let terminal_style = |role| {
        let style = presentation.effective_style(role);
        (style.fill.is_some()
            || style.transparent_fill.is_some()
            || style.stroke.is_some()
            || style.has_transparent_stroke()
            || style.stroke_width.is_some()
            || style.dash.is_some()
            || style.shadow.is_some())
        .then_some(style)
    };
    let mut endpoints = model
        .transitions
        .iter()
        .flat_map(|edge| [edge.from, edge.to]);
    let initial_style = endpoints
        .clone()
        .any(|endpoint| matches!(endpoint, Endpoint::Initial(_)))
        .then(|| terminal_style("circle start"))
        .flatten();
    let final_style = endpoints
        .any(|endpoint| matches!(endpoint, Endpoint::Final(_)))
        .then(|| terminal_style("circle end"))
        .flatten();
    let block = Block::new::<StateMachine>(ast.expanded.source().clone(), model);
    if endpoint_fills.is_empty()
        && initial_style.is_none()
        && final_style.is_none()
        && hidden_states.is_empty()
        && hide_empty_description.is_none()
    {
        presentation.attach(block)
    } else {
        presentation.attach_as(block, |uml| diagrs_behavioral::state::Presentation {
            uml,
            hidden_states,
            endpoint_fills,
            initial_style,
            final_style,
            hide_empty_description,
        })
    }
}
