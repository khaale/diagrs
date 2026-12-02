use std::collections::HashMap;

pub use diagrs_behavioral::timing::LifelineKind;
use diagrs_behavioral::timing::{Event, EventKind, Lifeline, LifelineId, Model, Time, Timing};
use diagrs_core::{Block, Diagnostic, DiagnosticKind};

use super::{declaration, identifier, keyword, located, nonempty, quoted};
use crate::ast::{Ast, NodeKind};

#[derive(Debug, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    Lifeline {
        notation: LifelineKind,
        name: String,
        alias: String,
    },
    At {
        time: i64,
    },
    Change {
        lifeline: String,
        state: String,
    },
    Message {
        from: String,
        to: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        arrow: Option<String>,
        label: Option<String>,
    },
}

pub(super) fn recognizes(line: &str) -> bool {
    ["robust", "concise", "binary", "clock"]
        .into_iter()
        .any(|word| declaration(line, word).is_some())
}

pub(super) fn parse(line: &str) -> Option<Command> {
    for (word, notation) in [
        ("robust", LifelineKind::Robust),
        ("concise", LifelineKind::Concise),
    ] {
        if let Some(rest) = declaration(line, word) {
            let (name, rest) = quoted(rest)?;
            let alias = identifier(keyword(rest, "as")?)?;
            return Some(Command::Lifeline {
                notation,
                name: name.to_owned(),
                alias: alias.to_owned(),
            });
        }
    }
    if let Some(time) = line.strip_prefix('@') {
        if !time.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let time = time.parse::<i64>().ok()?;
        return (0..=9_007_199_254_740_991)
            .contains(&time)
            .then_some(Command::At { time });
    }
    if let Some((lifeline, state)) = line.split_once(" is ") {
        if let Some(lifeline) = identifier(lifeline.trim()) {
            let state = match quoted(state.trim()) {
                Some((state, "")) => state,
                _ => identifier(state.trim())?,
            };
            return Some(Command::Change {
                lifeline: lifeline.to_owned(),
                state: state.to_owned(),
            });
        }
    }
    let (message, label) = line
        .split_once(':')
        .map_or((line, None), |(message, label)| {
            (message, nonempty(label).map(str::to_owned))
        });
    let (from, rest) = crate::ast::name_token(message).ok()?;
    let (arrow, to) = crate::styles::connector::token(rest);
    let (shaft, _) = crate::styles::connector::ConnectorStyle::from_token(arrow, None)?;
    let body = shaft.strip_suffix('>')?;
    if body.is_empty()
        || !body.bytes().all(|ch| ch == b'-')
        || arrow.split_once(']').is_some_and(|(_, tail)| tail != ">")
    {
        return None;
    }
    Some(Command::Message {
        from: identifier(from.trim())?.to_owned(),
        to: identifier(to.trim())?.to_owned(),
        arrow: (arrow != "->").then(|| arrow.to_owned()),
        label,
    })
}

pub(super) fn lower(ast: &Ast<'_>, diagnostics: &mut Vec<Diagnostic>) -> Block {
    let mut model = Model::default();
    let mut presentation = crate::uml_presentation::Source::new(ast, "timingdiagram");
    let mut names = HashMap::new();
    let mut time = None;
    let mut invalid_time = false;
    let mut annotation_index = 0;
    let mut note_times = std::collections::BTreeMap::new();
    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        let command = match &node.kind {
            NodeKind::Shared(crate::ast::shared::Command::Annotation {
                kind,
                placement,
                targets,
                ..
            }) => {
                if *kind == diagrs_core::AnnotationKind::Note {
                    if matches!(placement.as_str(), "top" | "bottom")
                        && matches!(targets.as_slice(), [name] if names.contains_key(name))
                        && !invalid_time
                    {
                        note_times.insert(annotation_index, time.map_or(Time(0), |(time, _)| time));
                    } else {
                        diagnostics.push(located(
                            origin,
                            DiagnosticKind::Unsupported,
                            "Timing note requires a declared lifeline and a supported time cursor",
                        ));
                    }
                }
                annotation_index += 1;
                continue;
            }
            NodeKind::Timing(command) => command,
            // A relative or unrecognized time command invalidates the cursor.
            NodeKind::Recovery { .. }
                if ast
                    .expanded
                    .text()
                    .slice(&node.span)
                    .unwrap()
                    .starts_with('@') =>
            {
                time = None;
                invalid_time = true;
                continue;
            }
            _ => continue,
        };
        let mut resolve = |alias: &str| {
            names.get(alias).copied().or_else(|| {
                diagnostics.push(located(
                    origin,
                    DiagnosticKind::Resolution,
                    format!("Unknown lifeline {alias}"),
                ));
                None
            })
        };
        let fact = match command {
            Command::Lifeline {
                name,
                alias,
                notation,
            } => {
                if names.contains_key(alias) {
                    diagnostics.push(located(
                        origin,
                        DiagnosticKind::Unsupported,
                        "Repeated lifeline declaration",
                    ));
                } else {
                    names.insert(alias.clone(), LifelineId(model.lifelines.len()));
                    presentation.label(&node.span, name, name, false);
                    presentation.style(&node.span, "");
                    model.lifelines.push(Lifeline {
                        kind: *notation,
                        name: name.clone(),
                        alias: alias.clone(),
                        origin: origin.clone(),
                    });
                }
                continue;
            }
            Command::At { time: value } => {
                time = Some((Time(*value), origin));
                invalid_time = false;
                continue;
            }
            Command::Change { lifeline, state } => {
                resolve(lifeline).map(|lifeline| EventKind::Change {
                    lifeline,
                    state: state.clone(),
                })
            }
            Command::Message {
                from, to, label, ..
            } => {
                let from = resolve(from);
                let to = resolve(to);
                from.zip(to).map(|(from, to)| EventKind::Message {
                    from,
                    to,
                    label: label.clone(),
                })
            }
        };
        if let Some(kind) = fact {
            if let Some((time, time_origin)) = time {
                let (label, role) = match &kind {
                    EventKind::Change { lifeline, state } => {
                        let role = match model.lifelines[lifeline.0].kind {
                            LifelineKind::Robust => "robust",
                            LifelineKind::Concise => "concise",
                        };
                        (Some(state), role)
                    }
                    EventKind::Message { label, .. } => (label.as_ref(), "arrow"),
                };
                if let Some(label) = label {
                    presentation.label(&node.span, label, label, true);
                }
                if let Command::Message { arrow, .. } = command {
                    // The pinned Timing renderer consumes bracketed color only.
                    let color = arrow.as_deref().and_then(|token| {
                        crate::styles::connector::ConnectorStyle::from_token(token, None)?
                            .1
                            .color
                    });
                    presentation.timing_connector(&node.span, color);
                } else {
                    presentation.style(&node.span, role);
                }
                model.events.push(Event {
                    time,
                    time_origin: time_origin.clone(),
                    kind,
                    origin: origin.clone(),
                });
            } else {
                diagnostics.push(located(
                    origin,
                    DiagnosticKind::Unsupported,
                    "Event requires a supported explicit time",
                ));
            }
        }
    }
    model.events.sort_by_key(|event| event.time);
    presentation.annotations(
        |_, name| {
            names
                .get(name)
                .map(|id: &LifelineId| diagrs_core::UmlNodeKey::Element(id.0))
        },
        diagnostics,
    );
    for index in note_times.keys() {
        presentation.data_mut().document.annotations[*index].without_leader = true;
    }
    let style = diagrs_behavioral::timing::Presentation {
        note_times,
        frame: presentation.effective_style(""),
        timeline: presentation.effective_style("timeline"),
        timegrid: presentation.effective_style("timegrid"),
        ..Default::default()
    };
    let block = Block::new::<Timing>(ast.expanded.source().clone(), model);
    if style.has_frame_or_ruler_style() || !style.note_times.is_empty() {
        presentation.attach_as(block, |uml| diagrs_behavioral::timing::Presentation {
            uml,
            ..style
        })
    } else {
        presentation.attach(block)
    }
}
