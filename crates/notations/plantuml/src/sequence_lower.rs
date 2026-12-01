use std::collections::{HashMap, HashSet};

use diagrs_core::{Block, Diagnostic, DiagnosticKind, EngineRequest, Origin};
use diagrs_sequence::{
    Activation, ActivationChange, ActivationId, ActivationKind, Alternative, Branch, BranchId,
    Endpoint, Event, EventId, EventKind, Message, Model, ParallelGroup, ParallelId, Participant,
    ParticipantId, ParticipantKind, Sequence,
};

use crate::ast::{sequence as syntax, Ast, NodeKind};

pub(crate) fn lower(ast: &Ast) -> Block {
    let teoz = ast.nodes().iter().rev().find_map(|node| match node.kind {
        NodeKind::Sequence(syntax::Command::Teoz(enabled)) => Some(enabled),
        _ => None,
    });
    let mut lowerer = Lowerer {
        teoz: teoz.unwrap_or(false),
        diagnostics: ast.expanded.diagnostics.clone(),
        ..Lowerer::default()
    };
    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        match &node.kind {
            NodeKind::Sequence(command) => lowerer.command(command, origin),
            NodeKind::Recovery { diagnostic } => lowerer.diagnostics.push(diagnostic.clone()),
            NodeKind::LayoutRequest(name) => {
                lowerer.engine = Some(EngineRequest {
                    name: name.clone(),
                    origin: origin.clone(),
                });
            }
            _ => {}
        }
    }
    for (event, _) in &lowerer.fragments {
        lowerer.diagnostics.push(Diagnostic::located(
            DiagnosticKind::Syntax,
            "Missing end for sequence alternative",
            lowerer.model.events[event.0].origin.location().clone(),
        ));
    }
    Block::new::<Sequence>(ast.expanded.source().clone(), lowerer.model)
        .with_diagnostics(lowerer.diagnostics)
        .with_engine_request(lowerer.engine)
}

#[derive(Default)]
struct Lowerer {
    model: Model,
    names: HashMap<String, ParticipantId>,
    // The alternative and its current branch, from outermost to innermost.
    fragments: Vec<(EventId, BranchId)>,
    active: HashMap<ParticipantId, Vec<ActivationId>>,
    last_message: Option<EventId>,
    lifetime_anchor: Option<LifetimeAnchor>,
    deactivated_on_anchor: HashSet<ParticipantId>,
    diagnostics: Vec<Diagnostic>,
    engine: Option<EngineRequest>,
    teoz: bool,
}

enum LifetimeAnchor {
    Message([Endpoint; 2]),
    FragmentEnd,
}

impl Lowerer {
    fn command(&mut self, command: &syntax::Command, origin: &Origin) {
        use syntax::Command;
        match command {
            Command::Participant(declaration) => self.declare(declaration, origin),
            Command::Message(message) => self.message(message, origin),
            Command::Activation { participant, kind } => {
                self.standalone_activation(participant, *kind, origin);
            }
            Command::Alt(label) => {
                let branch = self.new_branch(label, origin);
                let event = self.event(
                    EventKind::Alternative(Alternative {
                        branches: vec![branch],
                        end: None,
                    }),
                    origin,
                );
                self.fragments.push((event, branch));
                self.last_message = None;
            }
            Command::Else(label) => {
                if let Some((event, _)) = self.fragments.last().copied() {
                    let branch = self.new_branch(label, origin);
                    self.alternative(event).branches.push(branch);
                    self.fragments.last_mut().unwrap().1 = branch;
                    self.last_message = None;
                } else {
                    self.problem(
                        DiagnosticKind::Syntax,
                        "Unexpected else in sequence",
                        origin,
                    );
                }
            }
            Command::End => {
                if let Some((event, _)) = self.fragments.pop() {
                    self.alternative(event).end = Some(origin.clone());
                    self.lifetime_anchor = Some(LifetimeAnchor::FragmentEnd);
                    self.deactivated_on_anchor.clear();
                    self.last_message = None;
                } else {
                    self.problem(DiagnosticKind::Syntax, "Unexpected end in sequence", origin);
                }
            }
            Command::Teoz(_) => {}
        }
    }

    fn standalone_activation(&mut self, name: &str, kind: ActivationKind, origin: &Origin) {
        let participant = self.participant(name, origin);
        let on_message = matches!(
            self.lifetime_anchor,
            Some(LifetimeAnchor::Message(endpoints)) if endpoints.contains(&Endpoint::Participant(participant))
        );
        match kind {
            ActivationKind::End
                if self.lifetime_anchor.is_none()
                    && self.active.get(&participant).is_none_or(Vec::is_empty) =>
            {
                self.problem(
                    DiagnosticKind::Syntax,
                    "Cannot deactivate before an activation or message",
                    origin,
                );
                return;
            }
            ActivationKind::End if on_message => {
                self.deactivated_on_anchor.insert(participant);
            }
            ActivationKind::Start
                if on_message && self.deactivated_on_anchor.contains(&participant) =>
            {
                self.problem(
                    DiagnosticKind::Syntax,
                    "Cannot reactivate a participant deactivated on the same message",
                    origin,
                );
                return;
            }
            _ => {}
        }
        let change = ActivationChange { participant, kind };
        let event = self.event(EventKind::Activation(change), origin);
        self.apply_activation(change, event);
    }

    fn problem(&mut self, kind: DiagnosticKind, message: &str, origin: &Origin) {
        self.diagnostics.push(Diagnostic::located(
            kind,
            message,
            origin.location().clone(),
        ));
    }

    fn declare(&mut self, declaration: &syntax::Declaration, origin: &Origin) {
        let key = declaration.alias.as_ref().unwrap_or(&declaration.name);
        if self.names.contains_key(key) {
            self.problem(
                DiagnosticKind::Unsupported,
                "Repeated participant declarations can change participant order",
                origin,
            );
            return;
        }
        let id = ParticipantId(self.model.participants.len());
        self.names.insert(key.clone(), id);
        self.model.participants.push(Participant {
            name: declaration.name.clone(),
            alias: declaration.alias.clone(),
            kind: declaration.kind,
            implicit: false,
            origin: origin.clone(),
        });
    }

    fn participant(&mut self, name: &str, origin: &Origin) -> ParticipantId {
        *self.names.entry(name.to_owned()).or_insert_with(|| {
            let id = ParticipantId(self.model.participants.len());
            self.model.participants.push(Participant {
                name: name.to_owned(),
                alias: None,
                kind: ParticipantKind::Participant,
                implicit: true,
                origin: origin.clone(),
            });
            id
        })
    }

    fn endpoint(&mut self, endpoint: &syntax::Endpoint, origin: &Origin) -> Endpoint {
        match endpoint {
            syntax::Endpoint::Named(name) => Endpoint::Participant(self.participant(name, origin)),
            syntax::Endpoint::External(side) => Endpoint::External(*side),
        }
    }

    fn message(&mut self, message: &syntax::Message, origin: &Origin) {
        let left = self.endpoint(&message.left, origin);
        let right = self.endpoint(&message.right, origin);
        let (source, target) = if message.points_left {
            (right, left)
        } else {
            (left, right)
        };
        let changes: Vec<_> = message
            .changes
            .iter()
            .filter_map(|&kind| {
                let endpoint = match kind {
                    ActivationKind::Start => target,
                    ActivationKind::End => source,
                };
                endpoint
                    .participant()
                    .map(|participant| ActivationChange { participant, kind })
            })
            .collect();

        let previous_message = self.last_message;
        let id = self.event(
            EventKind::Message(Message {
                source,
                target,
                label: message.label.clone(),
                head: message.head,
                line: message.line,
                changes: changes.clone(),
                parallel: None,
            }),
            origin,
        );
        if message.parallel_marker.is_some() {
            if let (true, Some(previous)) = (self.teoz, previous_message) {
                self.join_parallel(previous, id);
            } else {
                self.problem(
                    DiagnosticKind::Unsupported,
                    "The parallel marker requires Teoz and a previous message in the same branch",
                    origin,
                );
            }
        }
        self.last_message = Some(id);
        self.lifetime_anchor = Some(LifetimeAnchor::Message([source, target]));
        self.deactivated_on_anchor.clear();
        for change in changes {
            if change.kind == ActivationKind::End {
                self.deactivated_on_anchor.insert(change.participant);
            }
            self.apply_activation(change, id);
        }
    }

    fn branch(&self) -> BranchId {
        self.fragments
            .last()
            .map_or(Model::ROOT, |(_, branch)| *branch)
    }

    fn event(&mut self, kind: EventKind, origin: &Origin) -> EventId {
        let id = EventId(self.model.events.len());
        let branch = self.branch();
        self.model.events.push(Event {
            branch,
            kind,
            origin: origin.clone(),
        });
        self.model.branches[branch.0].events.push(id);
        id
    }

    fn new_branch(&mut self, label: &Option<String>, origin: &Origin) -> BranchId {
        let id = BranchId(self.model.branches.len());
        self.model.branches.push(Branch {
            label: label.clone(),
            origin: Some(origin.clone()),
            events: Vec::new(),
        });
        id
    }

    fn alternative(&mut self, id: EventId) -> &mut Alternative {
        let EventKind::Alternative(alternative) = &mut self.model.events[id.0].kind else {
            unreachable!("fragment stack contains only alternatives")
        };
        alternative
    }

    fn message_event(&mut self, id: EventId) -> &mut Message {
        let EventKind::Message(message) = &mut self.model.events[id.0].kind else {
            unreachable!("parallel groups contain only messages")
        };
        message
    }

    fn join_parallel(&mut self, previous: EventId, current: EventId) {
        let group = if let Some(group) = self.message_event(previous).parallel {
            group
        } else {
            let group = ParallelId(self.model.parallel_groups.len());
            self.model.parallel_groups.push(ParallelGroup {
                branch: self.branch(),
                events: vec![previous],
            });
            self.message_event(previous).parallel = Some(group);
            group
        };
        self.model.parallel_groups[group.0].events.push(current);
        self.message_event(current).parallel = Some(group);
    }

    fn apply_activation(&mut self, change: ActivationChange, event: EventId) {
        let stack = self.active.entry(change.participant).or_default();
        match change.kind {
            ActivationKind::Start => {
                let id = ActivationId(self.model.activations.len());
                self.model.activations.push(Activation {
                    participant: change.participant,
                    start: event,
                    end: None,
                    depth: stack.len(),
                });
                stack.push(id);
            }
            ActivationKind::End => {
                if let Some(id) = stack.pop() {
                    self.model.activations[id.0].end = Some(event);
                }
            }
        }
    }
}
