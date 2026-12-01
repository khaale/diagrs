//! The sequence view, measurement and root-space geometry exchanged with layout engines.

use std::collections::BTreeMap;

use diagrs_core::Origin;
use diagrs_graphics::{
    Color, Font, Item, MeasuredText, OccurrenceId, Paint, PathCommand, Point, Presenter, Rect,
    Scene, Size,
};

use crate::{
    ActivationId, ArrowHead, BranchId, Endpoint, EventId, EventKind, LineStyle, Model, ParallelId,
    ParticipantId, Sequence, Side,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelObject {
    Participant(ParticipantId),
    Event(EventId),
    Branch(BranchId),
    Activation(ActivationId),
}

pub struct View {
    model: Model,
    objects: Vec<ModelObject>,
}

impl View {
    pub fn model(&self) -> &Model {
        &self.model
    }

    pub fn association(&self, id: OccurrenceId) -> Option<(ModelObject, &Origin)> {
        let object = *self.objects.get(id.0)?;
        let origin = match object {
            ModelObject::Participant(id) => &self.model.participants[id.0].origin,
            ModelObject::Event(id) => &self.model.events[id.0].origin,
            ModelObject::Branch(id) => self.model.branches[id.0].origin.as_ref()?,
            ModelObject::Activation(id) => {
                &self.model.events[self.model.activations[id.0].start.0].origin
            }
        };
        Some((object, origin))
    }

    pub fn participant_id(&self, id: ParticipantId) -> OccurrenceId {
        OccurrenceId(id.0)
    }

    pub fn event_id(&self, id: EventId) -> OccurrenceId {
        OccurrenceId(self.model.participants.len() + id.0)
    }

    pub fn branch_id(&self, id: BranchId) -> OccurrenceId {
        OccurrenceId(self.model.participants.len() + self.model.events.len() + id.0)
    }

    pub fn activation_id(&self, id: ActivationId) -> OccurrenceId {
        OccurrenceId(self.branch_id(BranchId(self.model.branches.len())).0 + id.0)
    }

    fn endpoint(&self, endpoint: Endpoint) -> MeasuredEndpoint {
        match endpoint {
            Endpoint::Participant(id) => MeasuredEndpoint::Participant(self.participant_id(id)),
            Endpoint::External(side) => MeasuredEndpoint::External(side),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MeasuredEndpoint {
    Participant(OccurrenceId),
    External(Side),
}

#[derive(Clone, Debug)]
pub struct MeasuredParticipant {
    pub id: OccurrenceId,
    pub label: MeasuredText,
}

#[derive(Clone, Debug)]
pub struct MeasuredMessage {
    pub source: MeasuredEndpoint,
    pub target: MeasuredEndpoint,
    pub label: Option<MeasuredText>,
    pub parallel: Option<ParallelId>,
}

#[derive(Clone, Debug)]
pub enum MeasuredEvent {
    Message(MeasuredMessage),
    Activation { participant: OccurrenceId },
    Alternative { branches: Vec<OccurrenceId> },
}

#[derive(Clone, Debug)]
pub struct MeasuredBranch {
    pub label: Option<MeasuredText>,
    pub events: Vec<OccurrenceId>,
}

#[derive(Clone, Debug)]
pub struct MeasuredActivation {
    pub id: OccurrenceId,
    pub participant: OccurrenceId,
    pub start: OccurrenceId,
    pub end: Option<OccurrenceId>,
    pub depth: usize,
}

#[derive(Clone, Debug)]
pub struct MeasuredParallel {
    pub id: ParallelId,
    pub branch: OccurrenceId,
    pub events: Vec<OccurrenceId>,
}

#[derive(Clone, Debug)]
pub struct MeasuredSequence {
    pub participants: Vec<MeasuredParticipant>,
    pub root: OccurrenceId,
    pub branches: BTreeMap<OccurrenceId, MeasuredBranch>,
    pub events: BTreeMap<OccurrenceId, MeasuredEvent>,
    pub activations: Vec<MeasuredActivation>,
    pub parallel_groups: Vec<MeasuredParallel>,
}

#[derive(Clone, Debug)]
pub struct PlacedParticipant {
    pub header: Rect,
    pub label: Point,
    pub lifeline: [Point; 2],
}

#[derive(Clone, Debug)]
pub struct PlacedMessage {
    /// Ordered from semantic source to target, including bends for a self-message.
    pub route: Vec<Point>,
    pub label: Option<Point>,
}

#[derive(Clone, Debug)]
pub struct PlacedBranch {
    pub bounds: Rect,
    pub label: Option<Point>,
}

#[derive(Clone, Debug, Default)]
pub struct PlacedSequence {
    pub size: Size,
    pub participants: BTreeMap<OccurrenceId, PlacedParticipant>,
    pub messages: BTreeMap<OccurrenceId, PlacedMessage>,
    pub event_rows: BTreeMap<OccurrenceId, f64>,
    pub branches: BTreeMap<OccurrenceId, PlacedBranch>,
    pub fragments: BTreeMap<OccurrenceId, Rect>,
    pub activations: BTreeMap<OccurrenceId, Rect>,
}

pub struct SequencePresenter {
    font: Font,
}

impl SequencePresenter {
    pub fn new(font: Font) -> Self {
        Self { font }
    }

    fn measure_label(&self, label: &str) -> MeasuredText {
        self.font.measure(label, 14.0, 224.0)
    }
}

impl Presenter for SequencePresenter {
    type Family = Sequence;
    type View = View;
    type Measured = MeasuredSequence;
    type Placement = PlacedSequence;

    fn view(&self, model: &Model) -> View {
        let objects = (0..model.participants.len())
            .map(|index| ModelObject::Participant(ParticipantId(index)))
            .chain((0..model.events.len()).map(|index| ModelObject::Event(EventId(index))))
            .chain((0..model.branches.len()).map(|index| ModelObject::Branch(BranchId(index))))
            .chain(
                (0..model.activations.len())
                    .map(|index| ModelObject::Activation(ActivationId(index))),
            )
            .collect();
        View {
            model: model.clone(),
            objects,
        }
    }

    fn measure(&self, view: &View) -> MeasuredSequence {
        let model = view.model();
        let participants = model
            .participants()
            .map(|(id, participant)| MeasuredParticipant {
                id: view.participant_id(id),
                label: self.measure_label(&participant.name),
            })
            .collect();

        let events = model
            .events
            .iter()
            .enumerate()
            .map(|(index, event)| {
                let item = match &event.kind {
                    EventKind::Message(message) => MeasuredEvent::Message(MeasuredMessage {
                        source: view.endpoint(message.source),
                        target: view.endpoint(message.target),
                        label: message
                            .label
                            .as_deref()
                            .filter(|label| !label.is_empty())
                            .map(|label| self.measure_label(label)),
                        parallel: message.parallel,
                    }),
                    EventKind::Activation(change) => MeasuredEvent::Activation {
                        participant: view.participant_id(change.participant),
                    },
                    EventKind::Alternative(alternative) => MeasuredEvent::Alternative {
                        branches: alternative
                            .branches
                            .iter()
                            .map(|&id| view.branch_id(id))
                            .collect(),
                    },
                };
                (view.event_id(EventId(index)), item)
            })
            .collect();

        let first_branches: std::collections::HashSet<_> = model
            .events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::Alternative(alternative) => alternative.branches.first().copied(),
                _ => None,
            })
            .collect();
        let branches = model
            .branches
            .iter()
            .enumerate()
            .map(|(index, branch)| {
                let id = BranchId(index);
                let label = match (first_branches.contains(&id), branch.label.as_deref()) {
                    (true, Some(label)) => Some(format!("alt [{label}]")),
                    (true, None) => Some("alt".to_owned()),
                    (false, Some(label)) => Some(format!("[{label}]")),
                    (false, None) => None,
                };
                (
                    view.branch_id(id),
                    MeasuredBranch {
                        label: label.as_deref().map(|label| self.measure_label(label)),
                        events: branch
                            .events
                            .iter()
                            .map(|&event| view.event_id(event))
                            .collect(),
                    },
                )
            })
            .collect();

        let activations = model
            .activations
            .iter()
            .enumerate()
            .map(|(index, activation)| MeasuredActivation {
                id: view.activation_id(ActivationId(index)),
                participant: view.participant_id(activation.participant),
                start: view.event_id(activation.start),
                end: activation.end.map(|event| view.event_id(event)),
                depth: activation.depth,
            })
            .collect();
        let parallel_groups = model
            .parallel_groups
            .iter()
            .enumerate()
            .map(|(index, group)| MeasuredParallel {
                id: ParallelId(index),
                branch: view.branch_id(group.branch),
                events: group
                    .events
                    .iter()
                    .map(|&event| view.event_id(event))
                    .collect(),
            })
            .collect();
        MeasuredSequence {
            participants,
            root: view.branch_id(Model::ROOT),
            branches,
            events,
            activations,
            parallel_groups,
        }
    }

    fn paint(&self, view: &View, placement: &PlacedSequence) -> Scene {
        self.paint_with_measurements(view, &self.measure(view), placement)
    }

    fn paint_with_measurements(
        &self,
        view: &View,
        measured: &MeasuredSequence,
        placement: &PlacedSequence,
    ) -> Scene {
        let mut scene = Scene {
            size: placement.size,
            ..Scene::default()
        };
        for (&id, bounds) in &placement.fragments {
            let far = bounds.origin.offset(Point {
                x: bounds.size.width,
                y: bounds.size.height,
            });
            path(
                &mut scene,
                id,
                &[
                    bounds.origin,
                    Point {
                        x: far.x,
                        y: bounds.origin.y,
                    },
                    far,
                    Point {
                        x: bounds.origin.x,
                        y: far.y,
                    },
                    bounds.origin,
                ],
                false,
                false,
            );
        }
        for (&id, branch) in &placement.branches {
            let top = branch.bounds.origin;
            path(
                &mut scene,
                id,
                &[
                    top,
                    Point {
                        x: top.x + branch.bounds.size.width,
                        y: top.y,
                    },
                ],
                true,
                false,
            );
            let label = measured
                .branches
                .get(&id)
                .and_then(|branch| branch.label.as_ref());
            if let (Some(at), Some(label)) = (branch.label, label) {
                text(&mut scene, id, at, label);
            }
        }
        for participant in &measured.participants {
            let id = participant.id;
            let Some(placed) = placement.participants.get(&id) else {
                continue;
            };
            path(&mut scene, id, &placed.lifeline, true, false);
            rectangle(&mut scene, id, placed.header, Color(236, 241, 250));
            text(&mut scene, id, placed.label, &participant.label);
        }
        for (&id, &bounds) in &placement.activations {
            rectangle(&mut scene, id, bounds, Color::WHITE);
        }
        for (&id, placed) in &placement.messages {
            let Some((ModelObject::Event(event), _)) = view.association(id) else {
                continue;
            };
            let EventKind::Message(message) = &view.model.events[event.0].kind else {
                continue;
            };
            path(
                &mut scene,
                id,
                &placed.route,
                message.line == LineStyle::Dashed,
                false,
            );
            arrowhead(&mut scene, id, &placed.route, message.head);
            let Some(MeasuredEvent::Message(measured_message)) = measured.events.get(&id) else {
                continue;
            };
            if let (Some(at), Some(label)) = (placed.label, &measured_message.label) {
                text(&mut scene, id, at, label);
            }
        }
        scene
    }
}

fn rectangle(scene: &mut Scene, id: OccurrenceId, bounds: Rect, fill: Color) {
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::Box {
            bounds,
            fill,
            stroke: Color::BLACK,
        },
    });
}

fn text(scene: &mut Scene, id: OccurrenceId, origin: Point, label: &MeasuredText) {
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::Text {
            origin,
            text: label.clone(),
            fill: Color::BLACK,
        },
    });
}

fn path(scene: &mut Scene, id: OccurrenceId, points: &[Point], dashed: bool, filled: bool) {
    let Some(&first) = points.first() else { return };
    let mut commands = vec![PathCommand::Move(first)];
    if dashed {
        for segment in points.windows(2) {
            let [from, to] = [segment[0], segment[1]];
            let length = (to.x - from.x).hypot(to.y - from.y);
            let step = (length / 2048.0).max(9.0);
            let mut start = 0.0;
            while start < length && length.is_finite() {
                let along = |distance: f64| Point {
                    x: from.x + (to.x - from.x) * distance / length,
                    y: from.y + (to.y - from.y) * distance / length,
                };
                commands.push(PathCommand::Move(along(start)));
                commands.push(PathCommand::Line(along(
                    (start + step * (5.0 / 9.0)).min(length),
                )));
                start += step;
            }
        }
    } else {
        commands.extend(points[1..].iter().copied().map(PathCommand::Line));
    }
    if filled {
        commands.push(PathCommand::Close);
    }
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::Path {
            commands,
            fill: filled.then_some(Color::BLACK),
            stroke: Some(Color::BLACK),
        },
    });
}

fn arrowhead(scene: &mut Scene, id: OccurrenceId, route: &[Point], head: ArrowHead) {
    let [.., previous, tip] = route else { return };
    let dx = tip.x - previous.x;
    let dy = tip.y - previous.y;
    let length = dx.hypot(dy);
    if length <= f64::EPSILON {
        return;
    }
    let base = Point {
        x: tip.x - dx / length * 8.0,
        y: tip.y - dy / length * 8.0,
    };
    let perpendicular = Point {
        x: -dy / length * 4.0,
        y: dx / length * 4.0,
    };
    path(
        scene,
        id,
        &[
            base.offset(perpendicular),
            *tip,
            Point {
                x: base.x - perpendicular.x,
                y: base.y - perpendicular.y,
            },
        ],
        false,
        head == ArrowHead::Filled,
    );
}
