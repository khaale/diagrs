use std::collections::{hash_map::Entry, HashMap};

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Origin, SourceSpan};
use diagrs_sequence::{
    Alternative, ArrowHead, Branch, BranchId, Endpoint, Event, EventId, EventKind, LineStyle,
    Message, Model, Participant, ParticipantId, ParticipantKind, Sequence,
};

use crate::ast::{Ast, Command, Token};

pub(crate) fn lower(ast: &Ast) -> Block {
    let mut lowerer = Lowerer::default();
    for node in &ast.nodes {
        lowerer.command(&node.command, &node.span);
    }
    for (event, _) in &lowerer.alternatives {
        lowerer.diagnostics.push(syntax_error(
            "Missing end for Mermaid alternative",
            lowerer.model.events[event.0].origin.location(),
        ));
    }
    Block::new::<Sequence>(ast.source.clone(), lowerer.model).with_diagnostics(lowerer.diagnostics)
}

#[derive(Default)]
struct Lowerer<'a> {
    model: Model,
    participants: HashMap<&'a str, ParticipantId>,
    alternatives: Vec<(EventId, BranchId)>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Lowerer<'a> {
    fn command(&mut self, command: &'a Command, span: &SourceSpan) {
        let origin = Origin::direct(span.clone());
        match command {
            Command::Participant { id, label } => {
                let label = self.label(label.as_ref());
                let participant = self.participant(id);
                let participant = &mut self.model.participants[participant.0];
                if participant.implicit {
                    participant.origin = origin;
                    participant.implicit = false;
                    if let Some(label) = label {
                        participant.alias = Some(id.text.clone());
                        participant.name = label;
                    }
                } else {
                    self.diagnostics.push(syntax_error(
                        "Repeated Mermaid participant declaration",
                        span,
                    ));
                }
            }
            Command::Message {
                from,
                arrow,
                to,
                label,
            } => {
                let source = Endpoint::Participant(self.participant(from));
                let target = Endpoint::Participant(self.participant(to));
                let line = if arrow.text == "-->>" {
                    LineStyle::Dashed
                } else {
                    LineStyle::Solid
                };
                let label = self.label(Some(label));
                self.event(
                    EventKind::Message(Message {
                        arrow_details: Default::default(),
                        source,
                        target,
                        label,
                        line,
                        head: ArrowHead::Filled,
                        changes: Vec::new(),
                        parallel: None,
                    }),
                    origin,
                );
            }
            Command::Alt(label) => {
                let branch = self.branch(label.as_ref(), origin.clone());
                let event = self.event(
                    EventKind::Alternative(Alternative {
                        branches: vec![branch],
                        parallel: false,
                        end: None,
                    }),
                    origin,
                );
                self.alternatives.push((event, branch));
            }
            Command::Else(label) => {
                if let Some((event, _)) = self.alternatives.last().copied() {
                    let branch = self.branch(label.as_ref(), origin);
                    self.alternative(event).branches.push(branch);
                    self.alternatives.last_mut().unwrap().1 = branch;
                } else {
                    self.diagnostics
                        .push(syntax_error("Unexpected Mermaid else", span));
                }
            }
            Command::End => {
                if let Some((event, _)) = self.alternatives.pop() {
                    self.alternative(event).end = Some(origin);
                } else {
                    self.diagnostics
                        .push(syntax_error("Unexpected Mermaid end", span));
                }
            }
            Command::Recovery(diagnostic) => self.diagnostics.push(diagnostic.clone()),
        }
    }

    fn participant(&mut self, token: &'a Token) -> ParticipantId {
        match self.participants.entry(&token.text) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let id = ParticipantId(self.model.participants.len());
                self.model.participants.push(Participant {
                    name: token.text.clone(),
                    alias: None,
                    kind: ParticipantKind::Participant,
                    implicit: true,
                    origin: Origin::direct(token.span.clone()),
                });
                *entry.insert(id)
            }
        }
    }

    fn event(&mut self, kind: EventKind, origin: Origin) -> EventId {
        let branch = self
            .alternatives
            .last()
            .map_or(Model::ROOT, |frame| frame.1);
        let id = EventId(self.model.events.len());
        self.model.events.push(Event {
            branch,
            kind,
            origin,
        });
        self.model.branches[branch.0].events.push(id);
        id
    }

    fn branch(&mut self, label: Option<&Token>, origin: Origin) -> BranchId {
        let id = BranchId(self.model.branches.len());
        let label = self.label(label);
        self.model.branches.push(Branch {
            label,
            origin: Some(origin),
            events: Vec::new(),
        });
        id
    }

    fn label(&mut self, label: Option<&Token>) -> Option<String> {
        let label = label?;
        let text = label.text.as_str();
        let lower = text.to_ascii_lowercase();
        if text.contains(['<', '`', '#', ';'])
            || lower.starts_with("wrap:")
            || lower.starts_with("nowrap:")
        {
            self.diagnostics
                .push(unsupported("Unsupported Mermaid label syntax", &label.span));
            return None;
        }
        Some(text.to_owned())
    }

    fn alternative(&mut self, id: EventId) -> &mut Alternative {
        let EventKind::Alternative(alternative) = &mut self.model.events[id.0].kind else {
            unreachable!("only alternatives are pushed onto the stack")
        };
        alternative
    }
}

fn syntax_error(message: &str, span: &SourceSpan) -> Diagnostic {
    Diagnostic::located(DiagnosticKind::Syntax, message, span.clone())
}

fn unsupported(message: &str, span: &SourceSpan) -> Diagnostic {
    Diagnostic::located(DiagnosticKind::Unsupported, message, span.clone())
}
