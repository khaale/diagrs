//! The sequence view, measurement and root-space geometry exchanged with layout engines.

mod participant_glyph;

use std::collections::BTreeMap;

use diagrs_core::{
    rich_text::{Inline, Located, RichBlock, RichDocument, TextAlign, TextStyle},
    AnnotationKind, Block, Origin,
};
use diagrs_graphics::{
    annotate_with_note_anchors, link_object, AnnotationLabel, Color, Font, Item, LightTheme,
    MeasuredText, NoteTarget, OccurrenceId, Paint, PathCommand, Point, Presenter, Rect, Scene,
    Size,
};

use crate::{
    ActivationId, ActivationKind, ArrowHead, ArrowMark, ArrowPart, BranchId, Endpoint, EventId,
    EventKind, FragmentKind, LineStyle, Model, ParallelId, ParticipantBoxId, ParticipantId,
    ParticipantKind, Presentation, Sequence, SequenceDensity, Side,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelObject {
    Participant(ParticipantId),
    Event(EventId),
    Branch(BranchId),
    Activation(ActivationId),
    ParticipantBox(ParticipantBoxId),
}

pub struct View {
    model: Model,
    objects: Vec<ModelObject>,
    pub presentation: Presentation,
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
            ModelObject::ParticipantBox(id) => &self.model.participant_boxes[id.0].origin,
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

    pub fn box_id(&self, id: ParticipantBoxId) -> OccurrenceId {
        OccurrenceId(
            self.activation_id(ActivationId(self.model.activations.len()))
                .0
                + id.0,
        )
    }

    fn note_id(&self, index: usize) -> OccurrenceId {
        OccurrenceId(self.objects.len() + index)
    }

    fn delay_id(&self, index: usize) -> OccurrenceId {
        self.note_id(self.presentation.document.annotations.len() + index)
    }

    pub fn delay_origin(&self, id: OccurrenceId) -> Option<&Origin> {
        let index = id.0.checked_sub(self.delay_id(0).0)?;
        Some(&self.presentation.delays.get(index)?.origin)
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
    pub kind: ParticipantKind,
    pub repeat_header: bool,
    pub minimum_width: Option<f64>,
    pub creation: Option<OccurrenceId>,
    pub destruction: Option<OccurrenceId>,
    pub label: MeasuredText,
}

impl MeasuredParticipant {
    /// Size of the full participant head, including the glyph and measured text.
    pub fn head_size(&self, padding: Size, min_card_width: f64) -> Size {
        let mut size =
            participant_glyph::head_size(self.kind, self.label.size, padding, min_card_width);
        if let Some(width) = self.minimum_width {
            size.width = size.width.max(width);
        }
        size
    }

    /// Origin of the label inside a placed head envelope.
    pub fn label_origin(&self, bounds: Rect, center_x: f64) -> Point {
        participant_glyph::label_origin(self.kind, bounds, self.label.size, center_x)
    }
}

#[derive(Clone, Debug)]
pub struct MeasuredMessage {
    pub source: MeasuredEndpoint,
    pub target: MeasuredEndpoint,
    pub label: Option<MeasuredText>,
    /// Clearance on each side of the label, including any styled backing.
    pub label_padding: Size,
    pub parallel: Option<ParallelId>,
    pub short: bool,
    pub inclination: u32,
    pub label_alignment: Option<crate::MessageLabelAlignment>,
    pub label_direction: crate::MessageLabelDirection,
}

impl MeasuredMessage {
    /// Resolve the notation's label anchor to a physical alignment.
    pub fn resolved_label_alignment(
        &self,
        source_left: bool,
    ) -> Option<diagrs_core::rich_text::TextAlign> {
        use crate::MessageLabelAlignment::*;
        use diagrs_core::rich_text::TextAlign;
        let side = |left| {
            if left {
                TextAlign::Left
            } else {
                TextAlign::Right
            }
        };
        Some(match self.label_alignment? {
            Absolute(value) => value,
            First if self.label_direction.heads_at_both_ends => {
                side(!self.label_direction.reversed_definition)
            }
            First => side(source_left != self.label_direction.reversed_definition),
            Direction if !self.label_direction.heads_at_both_ends => side(source_left),
            ReverseDirection if !self.label_direction.heads_at_both_ends => side(!source_left),
            _ => TextAlign::Center,
        })
    }
}

#[derive(Clone, Debug)]
pub enum MeasuredEvent {
    Message(MeasuredMessage),
    Activation {
        participant: OccurrenceId,
    },
    /// A presentation annotation occupying a row between semantic events.
    Annotation {
        height: f64,
        message: Option<OccurrenceId>,
        side: Option<Side>,
    },
    Divider {
        label: Option<MeasuredText>,
        height: f64,
    },
    Delay {
        label: Option<MeasuredText>,
        height: f64,
    },
    Alternative {
        branches: Vec<OccurrenceId>,
    },
    Optional {
        branches: Vec<OccurrenceId>,
    },
    ParallelBranches {
        branches: Vec<OccurrenceId>,
    },
}

#[derive(Clone, Debug)]
pub struct MeasuredBranch {
    pub operator: Option<MeasuredText>,
    pub label: Option<MeasuredText>,
    pub label_padding: Size,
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
    pub density: SequenceDensity,
    pub message_span_labels: bool,
    pub foreground_fragments: bool,
    pub participants: Vec<MeasuredParticipant>,
    pub boxes: Vec<MeasuredBox>,
    pub root: OccurrenceId,
    pub branches: BTreeMap<OccurrenceId, MeasuredBranch>,
    pub events: BTreeMap<OccurrenceId, MeasuredEvent>,
    pub activations: Vec<MeasuredActivation>,
    pub parallel_groups: Vec<MeasuredParallel>,
    pub parallel_fragments: std::collections::BTreeSet<OccurrenceId>,
    pub annotations: Vec<AnnotationLabel>,
    pub notes: BTreeMap<usize, MeasuredNote>,
}

/// A targeted document note, keyed by its corresponding annotation index.
#[derive(Clone, Debug)]
pub struct MeasuredNote {
    pub occurrence: OccurrenceId,
    pub placement: String,
    pub message: Option<OccurrenceId>,
    pub fragment: Option<OccurrenceId>,
    pub targets: Vec<OccurrenceId>,
}

impl MeasuredSequence {
    /// Horizontal extents of attached notes and their connectors.
    pub fn note_horizontal_bounds(
        &self,
        placement: &PlacedSequence,
    ) -> BTreeMap<OccurrenceId, (f64, f64)> {
        if self.notes.is_empty() {
            return BTreeMap::new();
        }
        let obstacles = self.note_obstacles(placement);
        let mut previous = Vec::new();
        let mut bounds = BTreeMap::new();
        for (&index, note) in &self.notes {
            let Some(target) = self.note_anchor(index, placement) else {
                continue;
            };
            let anchor = target.bounds;
            let rect =
                self.annotations[index].note_bounds(anchor, &note.placement, &obstacles, &previous);
            previous.push(rect);
            // The connector reaches the target as well as the note itself.
            let left = anchor.origin.x.min(rect.origin.x);
            let right = (anchor.origin.x + anchor.size.width).max(rect.origin.x + rect.size.width);
            bounds.insert(note.occurrence, (left, right));
        }
        bounds
    }

    fn note_anchor(&self, index: usize, placement: &PlacedSequence) -> Option<NoteTarget> {
        let note = self.notes.get(&index)?;
        if let Some(message) = note.message {
            let placed = placement.messages.get(&message)?;
            let route = &placed.route;
            let mut left = route.iter().map(|point| point.x).reduce(f64::min)?;
            let mut right = route.iter().map(|point| point.x).reduce(f64::max)?;
            let mut y = route.first()?.y;
            if self.density == SequenceDensity::Compact {
                y = placement
                    .event_rows
                    .get(&note.occurrence)
                    .copied()
                    .unwrap_or(y);
                if let (Some(at), Some(MeasuredEvent::Message(event))) =
                    (placed.label, self.events.get(&message))
                {
                    if let Some(label) = &event.label {
                        left = left.min(at.x - event.label_padding.width);
                        right = right.max(at.x + label.size.width + event.label_padding.width);
                    }
                }
                for participant in &self.participants {
                    if participant.creation == Some(message) {
                        let head = placement.participants[&participant.id].header;
                        left = left.min(head.origin.x);
                        right = right.max(head.origin.x + head.size.width);
                    }
                }
            }
            return Some(NoteTarget {
                occurrence: message,
                bounds: Rect {
                    origin: Point {
                        x: left,
                        y,
                    },
                    size: Size {
                        width: right - left,
                        height: 0.0,
                    },
                },
            });
        }
        if let Some(fragment) = note.fragment {
            let frame = placement.fragments.get(&fragment).copied();
            let centers = || {
                placement
                    .participants
                    .values()
                    .map(|participant| participant.lifeline[0].x)
            };
            let bounds = match frame {
                Some(frame) if frame.size.width > 0.0 => frame,
                _ => {
                    let left = centers().reduce(f64::min)?;
                    let right = centers().reduce(f64::max)?;
                    Rect {
                        origin: Point {
                            x: left,
                            y: frame.map_or(*placement.event_rows.get(&fragment)?, |bounds| {
                                bounds.origin.y
                            }),
                        },
                        size: Size {
                            width: right - left,
                            height: frame.map_or(0.0, |bounds| bounds.size.height),
                        },
                    }
                }
            };
            return Some(NoteTarget {
                occurrence: fragment,
                bounds,
            });
        }
        let mut targets = note
            .targets
            .iter()
            .filter_map(|&id| self.note_target(index, placement, id));
        let first = targets.next()?;
        Some(NoteTarget {
            occurrence: first.occurrence,
            bounds: first.anchor(&note.placement, targets),
        })
    }

    fn note_target(
        &self,
        index: usize,
        placement: &PlacedSequence,
        occurrence: OccurrenceId,
    ) -> Option<NoteTarget> {
        let note = self.notes.get(&index)?;
        let participant = placement.participants.get(&occurrence)?;
        let bounds = if note.placement == "top" {
            participant.header
        } else {
            let row = placement
                .event_rows
                .get(&note.occurrence)
                .copied()
                .unwrap_or(participant.lifeline[0].y + 6.0);
            let y = if matches!(note.placement.as_str(), "over" | "across") {
                row
            } else {
                (row + self.annotations[index].note_height() / 2.0).min(participant.lifeline[1].y)
            };
            Rect {
                origin: Point {
                    x: participant.lifeline[0].x,
                    y,
                },
                size: Size::default(),
            }
        };
        Some(NoteTarget { occurrence, bounds })
    }

    fn note_obstacles(&self, placement: &PlacedSequence) -> Vec<Rect> {
        placement
            .participants
            .values()
            .flat_map(|participant| std::iter::once(participant.header).chain(participant.footbox))
            .chain(placement.messages.iter().filter_map(|(id, message)| {
                let origin = message.label?;
                let MeasuredEvent::Message(event) = self.events.get(id)? else {
                    return None;
                };
                Some(Rect {
                    origin,
                    size: event.label.as_ref()?.size,
                })
            }))
            .chain(placement.delays.values().copied())
            .chain(placement.dividers.values().copied())
            .chain(placement.messages.values().flat_map(|message| {
                message.route.windows(2).map(|segment| {
                    let [a, b] = [segment[0], segment[1]];
                    // Reserve space for the arrowhead as well as the routed stroke.
                    Rect {
                        origin: Point {
                            x: a.x.min(b.x) - 4.0,
                            y: a.y.min(b.y) - 4.0,
                        },
                        size: Size {
                            width: (a.x - b.x).abs() + 8.0,
                            height: (a.y - b.y).abs() + 8.0,
                        },
                    }
                })
            }))
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct MeasuredBox {
    pub occurrence: Option<OccurrenceId>,
    /// Index of the enclosing box in measurement order.
    pub parent: Option<usize>,
    pub first: OccurrenceId,
    pub last: OccurrenceId,
    pub title: Option<MeasuredText>,
    pub fill: Option<Color>,
}

impl MeasuredBox {
    /// The frame contains the participant headers and the full centered title.
    pub fn horizontal_bounds(&self, first_left: f64, last_right: f64) -> (f64, f64) {
        let center = (first_left + last_right) / 2.0;
        let half_width = ((last_right - first_left) / 2.0 + 6.0).max(
            self.title
                .as_ref()
                .map_or(0.0, |title| title.size.width / 2.0 + 5.0),
        );
        (center - half_width, center + half_width)
    }

    pub fn heading_clearance(&self) -> f64 {
        self.title
            .as_ref()
            .map_or(16.0, |title| (title.size.height + 2.0).max(16.0))
    }
}

#[derive(Clone, Debug)]
pub struct PlacedParticipant {
    pub header: Rect,
    /// Optional copy of the header at the end of the lifeline.
    pub footbox: Option<Rect>,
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
    pub operator_tab: Option<Rect>,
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
    pub delays: BTreeMap<OccurrenceId, Rect>,
    pub dividers: BTreeMap<OccurrenceId, Rect>,
    /// One frame per measured box segment, in measurement order.
    pub boxes: Vec<Rect>,
}

pub struct SequencePresenter {
    font: Font,
}

impl SequencePresenter {
    pub fn new(font: Font) -> Self {
        Self { font }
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
            .chain(
                (0..model.participant_boxes.len())
                    .map(|index| ModelObject::ParticipantBox(ParticipantBoxId(index))),
            )
            .collect();
        View {
            model: model.clone(),
            objects,
            presentation: Presentation::default(),
        }
    }

    fn view_with_source(&self, model: &Model, block: &Block) -> View {
        let mut view = self.view(model);
        if let Some(presentation) = block.presentation::<Presentation>() {
            view.presentation = presentation.clone();
        }
        view
    }

    fn measure(&self, view: &View) -> MeasuredSequence {
        self.measure_with_widths(view, &BTreeMap::new())
    }

    fn measure_with_widths(
        &self,
        view: &View,
        widths: &BTreeMap<OccurrenceId, f64>,
    ) -> MeasuredSequence {
        let width = |id| widths.get(&id).copied().unwrap_or(224.0);
        let arrow = &view.presentation.message_style;
        let message_font = arrow.font_name.as_ref().map(|name| name.value.as_str());
        let message_size = arrow
            .font_size
            .as_ref()
            .map_or(LightTheme::EDGE_SIZE, |value| value.value);
        let (bold, italic) = arrow
            .font_emphasis
            .as_ref()
            .map_or((false, false), |value| value.value);
        let message_width = |id, source, target| {
            widths.get(&id).copied().unwrap_or_else(|| {
                if let Some(width) = &arrow.wrap_width {
                    width.value
                } else if view.presentation.message_span_labels {
                    view.presentation.message_wrap.unwrap_or(f64::INFINITY)
                } else if source == target {
                    224.0
                } else {
                    view.presentation.message_wrap.unwrap_or(224.0)
                }
            })
        };
        let model = view.model();
        let mut creation = BTreeMap::new();
        let mut destruction = BTreeMap::new();
        for (index, event) in model.events.iter().enumerate() {
            match &event.kind {
                EventKind::Message(message) => {
                    for change in &message.changes {
                        match change.kind {
                            ActivationKind::Create => {
                                creation.insert(change.participant, view.event_id(EventId(index)));
                            }
                            ActivationKind::Destroy => {
                                destruction
                                    .insert(change.participant, view.event_id(EventId(index)));
                            }
                            _ => {}
                        }
                    }
                }
                EventKind::Activation(change) if change.kind == ActivationKind::Destroy => {
                    destruction.insert(change.participant, view.event_id(EventId(index)));
                }
                _ => {}
            }
        }
        let participants: Vec<_> = model
            .participants_in_display_order()
            .map(|(id, participant)| {
                let name = view
                    .presentation
                    .participant_labels
                    .get(&id)
                    .unwrap_or(&participant.name);
                let occurrence = view.participant_id(id);
                let style = view.presentation.participants.get(&id);
                let mut label = String::new();
                let show_stereotype = style
                    .and_then(|style| style.show_stereotype.as_ref())
                    .is_none_or(|value| value.value);
                if !view.presentation.hide_stereotypes && show_stereotype {
                    if let Some(stereotypes) = view.presentation.stereotypes.get(&id) {
                        for role in stereotypes {
                            label.push('«');
                            label.push_str(role);
                            label.push_str("»\n");
                        }
                    }
                }
                let font_name = style
                    .and_then(|s| s.font_name.as_ref())
                    .map(|name| name.value.as_str());
                let label_width = widths
                    .get(&occurrence)
                    .copied()
                    .or_else(|| style.and_then(|s| s.wrap_width.as_ref()).map(|v| v.value))
                    .unwrap_or(224.0);
                let (bold, italic) = style
                    .and_then(|s| s.font_emphasis.as_ref())
                    .map_or((false, false), |v| v.value);
                let size = style
                    .and_then(|style| style.font_size.as_ref())
                    .map_or(LightTheme::LABEL_SIZE, |size| size.value);
                let alignment = style
                    .and_then(diagrs_core::ElementStyle::line_alignment)
                    .unwrap_or(view.presentation.participant_line_alignment);
                let label = if let Some(document) = view.presentation.rich_participants.get(&id) {
                    let mut document = document.clone();
                    if !label.is_empty() {
                        document
                            .blocks
                            .insert(0, paragraph(label.trim_end().to_owned()));
                    }
                    self.font.measure_rich_aligned(
                        &document,
                        size,
                        label_width,
                        &TextStyle {
                            font: font_name.map(str::to_owned),
                            hyperlink: style.and_then(diagrs_core::ElementStyle::hyperlink_paint),
                            bold: Some(bold),
                            italic: Some(italic),
                            ..Default::default()
                        },
                        &view.presentation.document.sprites,
                        alignment,
                    )
                } else {
                    label.push_str(name);
                    let mut measured = self.font.for_run(font_name, &label).measure_styled(
                        &label,
                        size,
                        label_width,
                        bold,
                        italic,
                    );
                    measured.align_lines(alignment);
                    measured
                };
                MeasuredParticipant {
                    id: occurrence,
                    kind: participant.kind,
                    creation: creation.get(&id).copied(),
                    destruction: destruction.get(&id).copied(),
                    label: label.with_foreground_opacity(
                        style.and_then(diagrs_core::ElementStyle::text_alpha),
                    ),
                    minimum_width: style
                        .filter(|_| {
                            matches!(
                                participant.kind,
                                ParticipantKind::Participant | ParticipantKind::Collections
                            )
                        })
                        .and_then(|s| s.minimum_width.as_ref())
                        .map(|v| v.value),
                    repeat_header: view.presentation.show_footboxes
                        && !view.presentation.hidden.contains(&id),
                }
            })
            .collect();

        let message_alignment = view
            .presentation
            .message_alignment
            .as_ref()
            .map(|style| style.value);
        let message_lines = message_alignment
            .map(crate::MessageLabelAlignment::lines)
            .unwrap_or_default();
        let mut events: BTreeMap<_, _> = model
            .events
            .iter()
            .enumerate()
            .map(|(index, event)| {
                let item = match &event.kind {
                    EventKind::Message(message) => MeasuredEvent::Message(MeasuredMessage {
                        source: view.endpoint(message.source),
                        target: view.endpoint(message.target),
                        label: (if let Some(document) =
                            view.presentation.rich_events.get(&EventId(index))
                        {
                            Some(self.font.measure_rich_aligned(
                                document,
                                message_size,
                                message_width(
                                    view.event_id(EventId(index)),
                                    message.source,
                                    message.target,
                                ),
                                &TextStyle {
                                    font: message_font.map(str::to_owned),
                                    hyperlink: arrow.hyperlink_paint(),
                                    bold: Some(bold),
                                    italic: Some(italic),
                                    ..Default::default()
                                },
                                &view.presentation.document.sprites,
                                message_lines,
                            ))
                        } else {
                            view.presentation
                                .event_labels
                                .get(&EventId(index))
                                .or(message.label.as_ref())
                                .filter(|label| !label.is_empty())
                                .map(|label| {
                                    let mut measured =
                                        self.font.for_run(message_font, label).measure_styled(
                                            label,
                                            message_size,
                                            message_width(
                                                view.event_id(EventId(index)),
                                                message.source,
                                                message.target,
                                            ),
                                            bold,
                                            italic,
                                        );
                                    measured.align_lines(message_lines);
                                    measured
                                })
                        })
                        .map(|label| label.with_foreground_opacity(arrow.text_alpha())),
                        label_padding: LightTheme::LABEL_BACKING_PADDING,
                        parallel: message.parallel,
                        short: message.arrow_details.short,
                        inclination: message.arrow_details.inclination,
                        label_alignment: message_alignment,
                        label_direction: view
                            .presentation
                            .message_label_directions
                            .get(&EventId(index))
                            .copied()
                            .unwrap_or(crate::MessageLabelDirection {
                                reversed_definition: false,
                                heads_at_both_ends: message.arrow_details.bidirectional,
                            }),
                    }),
                    EventKind::Divider { label } => {
                        let id = view.event_id(EventId(index));
                        let wrap = widths.get(&id).copied().unwrap_or(f64::INFINITY);
                        let label =
                            if let Some(doc) = view.presentation.rich_events.get(&EventId(index)) {
                                Some(sequence_rich_label(
                                    &self.font,
                                    doc,
                                    LightTheme::EDGE_SIZE,
                                    wrap,
                                    false,
                                    &Default::default(),
                                    &view.presentation.document.sprites,
                                    Default::default(),
                                ))
                            } else {
                                (!label.is_empty())
                                    .then(|| self.font.measure(label, LightTheme::EDGE_SIZE, wrap))
                            };
                        let height = label.as_ref().map_or(8.0, |label| label.size.height + 8.0);
                        MeasuredEvent::Divider { label, height }
                    }
                    EventKind::Activation(change) => MeasuredEvent::Activation {
                        participant: view.participant_id(change.participant),
                    },
                    EventKind::Alternative(fragment)
                    | EventKind::Optional(fragment)
                    | EventKind::Loop(fragment)
                    | EventKind::Group(fragment)
                    | EventKind::Parallel(fragment)
                    | EventKind::Parallel2(fragment)
                    | EventKind::Break(fragment)
                    | EventKind::Critical(fragment)
                    | EventKind::Partition(fragment) => {
                        let branches = fragment
                            .branches
                            .iter()
                            .map(|&id| view.branch_id(id))
                            .collect();
                        match event.kind {
                            EventKind::Optional(_) => MeasuredEvent::Optional { branches },
                            EventKind::Parallel2(_) => MeasuredEvent::ParallelBranches { branches },
                            _ => MeasuredEvent::Alternative { branches },
                        }
                    }
                };
                (view.event_id(EventId(index)), item)
            })
            .collect();

        let first_branches: BTreeMap<_, _> = model
            .events
            .iter()
            .filter_map(|event| {
                let (kind, fragment) = event.kind.fragment()?;
                let keyword = match kind {
                    FragmentKind::Alternative => "alt",
                    FragmentKind::Optional => "opt",
                    FragmentKind::Loop => "loop",
                    FragmentKind::Group => "group",
                    FragmentKind::Parallel => "par",
                    FragmentKind::Parallel2 => "par2",
                    FragmentKind::Break => "break",
                    FragmentKind::Critical => "critical",
                    FragmentKind::Partition => "partition",
                };
                Some((*fragment.branches.first()?, keyword))
            })
            .collect();
        let group_style = &view.presentation.fragment_style;
        let tab_style = &view.presentation.fragment_header_style;
        let foreground_fragments = view.presentation.foreground_fragments;
        let mut branches: BTreeMap<_, _> = model
            .branches
            .iter()
            .enumerate()
            .map(|(index, branch)| {
                let id = BranchId(index);
                let text = view
                    .presentation
                    .branch_labels
                    .get(&id)
                    .or(branch.label.as_ref())
                    .map(String::as_str);
                let keyword = first_branches.get(&id).map(|&keyword| {
                    view.presentation
                        .fragment_titles
                        .get(&id)
                        .map_or(keyword, String::as_str)
                });
                (
                    view.branch_id(id),
                    MeasuredBranch {
                        operator: keyword.map(|keyword| {
                            sequence_label(
                                &self.font,
                                keyword,
                                LightTheme::EDGE_SIZE,
                                tab_style
                                    .wrap_width
                                    .as_ref()
                                    .map_or(f64::INFINITY, |v| v.value),
                                true,
                                tab_style,
                            )
                        }),
                        label: text.map(|label| {
                            let occurrence = view.branch_id(id);
                            let wrap = widths
                                .get(&occurrence)
                                .copied()
                                .or_else(|| group_style.wrap_width.as_ref().map(|v| v.value))
                                .unwrap_or(if foreground_fragments {
                                    f64::INFINITY
                                } else {
                                    224.0
                                });
                            if let Some(document) = view.presentation.rich_branches.get(&id) {
                                let mut document = document.clone();
                                if let Some(Located {
                                    value: RichBlock::Paragraph(content),
                                    ..
                                }) = document.blocks.first_mut()
                                {
                                    content.insert(
                                        0,
                                        Located::generated(Inline::Text("[".to_owned())),
                                    );
                                }
                                if let Some(Located {
                                    value: RichBlock::Paragraph(content),
                                    ..
                                }) = document.blocks.last_mut()
                                {
                                    content.push(Located::generated(Inline::Text("]".to_owned())));
                                }
                                sequence_rich_label(
                                    &self.font,
                                    &document,
                                    LightTheme::EDGE_SIZE,
                                    wrap,
                                    foreground_fragments,
                                    group_style,
                                    &view.presentation.document.sprites,
                                    Default::default(),
                                )
                            } else {
                                sequence_label(
                                    &self.font,
                                    &format!("[{label}]"),
                                    LightTheme::EDGE_SIZE,
                                    wrap,
                                    foreground_fragments,
                                    group_style,
                                )
                            }
                        }),
                        label_padding: LightTheme::LABEL_BACKING_PADDING,
                        events: branch
                            .events
                            .iter()
                            .map(|&event| view.event_id(event))
                            .collect(),
                    },
                )
            })
            .collect();

        let annotations: Vec<_> = view
            .presentation
            .document
            .annotations
            .iter()
            .enumerate()
            .map(|(index, annotation)| {
                AnnotationLabel::measure(
                    annotation,
                    &self.font,
                    &view.presentation.document.sprites,
                    widths.get(&view.note_id(index)).copied(),
                )
            })
            .collect();

        let notes: BTreeMap<_, _> = view
            .presentation
            .document
            .annotations
            .iter()
            .enumerate()
            .filter(|(_, annotation)| annotation.kind == AnnotationKind::Note)
            .filter_map(|(index, annotation)| {
                let message = view
                    .presentation
                    .message_notes
                    .get(&index)
                    .map(|&id| view.event_id(id));
                let fragment = view
                    .presentation
                    .fragment_notes
                    .get(&index)
                    .map(|&id| view.event_id(id));
                let targets: Vec<_> = annotation
                    .targets
                    .iter()
                    .filter(|id| !view.presentation.hidden.contains(id))
                    .map(|&id| view.participant_id(id))
                    .collect();
                (message.is_some() || fragment.is_some() || !targets.is_empty()).then(|| {
                    (
                        index,
                        MeasuredNote {
                            occurrence: view.note_id(index),
                            placement: annotation.placement.clone(),
                            message,
                            fragment,
                            targets,
                        },
                    )
                })
            })
            .collect();

        let note_rows = view
            .presentation
            .note_positions
            .iter()
            .filter_map(|(&index, position)| {
                let note = notes.get(&index)?;
                Some((
                    position,
                    note.occurrence,
                    MeasuredEvent::Annotation {
                        height: annotations[index].note_height(),
                        message: note.message,
                        side: match note.placement.as_str() {
                            "left" => Some(Side::Left),
                            "right" => Some(Side::Right),
                            _ => None,
                        },
                    },
                ))
            });
        let delay_rows = view
            .presentation
            .delays
            .iter()
            .enumerate()
            .map(|(index, delay)| {
                let id = view.delay_id(index);
                let label = delay.label.as_ref().map(|doc| {
                    sequence_rich_label(
                        &self.font,
                        doc,
                        LightTheme::EDGE_SIZE,
                        width(id),
                        false,
                        &view.presentation.lifeline_delay_style,
                        &view.presentation.document.sprites,
                        view.presentation.delay_line_alignment,
                    )
                });
                let height = label
                    .as_ref()
                    .map_or(24.0, |label| (label.size.height + 12.0).max(24.0));
                (&delay.position, id, MeasuredEvent::Delay { label, height })
            });
        // Insert in reverse source order to keep each branch's semantic index valid.
        let mut rows: Vec<_> = note_rows.chain(delay_rows).collect();
        rows.sort_by_key(|(position, _, _)| (position.before_event, position.order));
        for (position, id, item) in rows.into_iter().rev() {
            let Some(branch) = branches.get_mut(&view.branch_id(position.branch)) else {
                continue;
            };
            branch
                .events
                .insert(position.before_event.min(branch.events.len()), id);
            events.insert(id, item);
        }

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
        let measure_box = |index, first, last, label: &str, parent, occurrence| {
            let title = (!label.is_empty()).then(|| {
                sequence_label(
                    &self.font,
                    label,
                    13.0,
                    f64::INFINITY,
                    true,
                    &view.presentation.box_style,
                )
            });
            let fill = view
                .presentation
                .box_fills
                .get(&index)
                .map(|fill| fill.value.into());
            MeasuredBox {
                first,
                last,
                title,
                fill,
                parent,
                occurrence,
            }
        };
        let visible = |id: &ParticipantId| !view.presentation.hidden.contains(id);
        let boxes = if model.participant_boxes.is_empty() {
            view.presentation
                .document
                .groups
                .iter()
                .enumerate()
                .filter_map(|(index, group)| {
                    let mut members = group.members.iter().filter(|id| visible(id));
                    let first = *members.next()?;
                    let last = *members.next_back().unwrap_or(&first);
                    Some(measure_box(
                        index,
                        view.participant_id(first),
                        view.participant_id(last),
                        &group.label,
                        None,
                        None,
                    ))
                })
                .collect()
        } else {
            let mut memberships = vec![None; model.participants.len()];
            for (index, group) in model.participant_boxes.iter().enumerate() {
                for &id in &group.members {
                    memberships[id.0] = Some(index);
                }
            }
            let mut boxes = Vec::new();
            if view.presentation.nested_boxes {
                let mut ranges = vec![None::<(usize, usize)>; model.participant_boxes.len()];
                for (column, participant) in participants.iter().enumerate() {
                    let id = ParticipantId(participant.id.0);
                    if let Some(index) = memberships[id.0].filter(|_| visible(&id)) {
                        let range = ranges[index].get_or_insert((column, column));
                        range.1 = column;
                    }
                }
                // Child ranges contribute to ancestors even when the parent has no direct members.
                for (index, group) in model.participant_boxes.iter().enumerate().rev() {
                    if let (Some(parent), Some((first, last))) = (group.parent, ranges[index]) {
                        let range = ranges[parent.0].get_or_insert((first, last));
                        *range = (range.0.min(first), range.1.max(last));
                    }
                }
                let mut measured_indices = vec![None; ranges.len()];
                for (index, range) in ranges.into_iter().enumerate() {
                    if let Some((first, last)) = range {
                        let group = &model.participant_boxes[index];
                        let parent = group.parent.and_then(|id| measured_indices[id.0]);
                        measured_indices[index] = Some(boxes.len());
                        boxes.push(measure_box(
                            index,
                            participants[first].id,
                            participants[last].id,
                            &group.label,
                            parent,
                            Some(view.box_id(ParticipantBoxId(index))),
                        ));
                    }
                }
            } else {
                // Conventional PlantUML only paints contiguous runs of direct members.
                let visible_lanes: Vec<_> = participants
                    .iter()
                    .filter(|lane| visible(&ParticipantId(lane.id.0)))
                    .collect();
                for run in visible_lanes.chunk_by(|a, b| memberships[a.id.0] == memberships[b.id.0])
                {
                    let first = run[0].id;
                    if let Some(index) = memberships[first.0] {
                        let group = &model.participant_boxes[index];
                        boxes.push(measure_box(
                            index,
                            first,
                            run.last().unwrap().id,
                            &group.label,
                            None,
                            Some(view.box_id(ParticipantBoxId(index))),
                        ));
                    }
                }
            }
            boxes
        };
        let parallel_fragments = model
            .events
            .iter()
            .enumerate()
            .filter_map(|(index, event)| {
                let (_, fragment) = event.kind.fragment()?;
                fragment.parallel.then_some(view.event_id(EventId(index)))
            })
            .collect();

        MeasuredSequence {
            density: view.presentation.density,
            message_span_labels: view.presentation.message_span_labels,
            foreground_fragments,
            participants,
            boxes,
            root: view.branch_id(Model::ROOT),
            branches,
            events,
            activations,
            parallel_groups,
            parallel_fragments,
            annotations,
            notes,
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
        let canvas = view
            .presentation
            .document
            .canvas
            .as_ref()
            .map_or(LightTheme::CANVAS, |fill| fill.value.into());
        let box_style = &view.presentation.box_style;
        let fragment_style = &view.presentation.fragment_style;
        let tab_style = &view.presentation.fragment_header_style;
        let foreground_fragments = view.presentation.foreground_fragments;
        let frame_stroke_width = if foreground_fragments { 1.5 } else { 1.0 };
        let mut frame_foreground = Vec::new();
        let fragment_fill = fragment_style
            .fill
            .as_ref()
            .map_or(LightTheme::GROUP, |fill| fill.value.into());
        let fragment_border = fragment_style
            .stroke
            .as_ref()
            .map_or(LightTheme::LINE, |line| line.value.into());
        let mut activation_style = view.presentation.activation_style.clone();
        activation_style.corner_radius = None;
        activation_style.stroke_width = None;
        activation_style.dash = None;
        let box_fill = box_style.fill.as_ref().map_or_else(
            || {
                view.presentation
                    .document
                    .canvas
                    .as_ref()
                    .map_or(LightTheme::GROUP, |_| canvas)
            },
            |value| value.value.into(),
        );
        let box_border = box_style.stroke.as_ref().map_or_else(
            || {
                if box_style.corner_radius.is_some() {
                    Color(24, 24, 24)
                } else {
                    LightTheme::MUTED_LINE
                }
            },
            |value| value.value.into(),
        );
        let box_ink = box_style
            .text
            .as_ref()
            .map_or(Color::BLACK, |value| value.value.into());
        for (group, &bounds) in measured.boxes.iter().zip(&placement.boxes) {
            scene.items.push(Item {
                occurrence: group.occurrence,
                paint: decorated_box(bounds, box_fill, box_border, group.fill, box_style),
            });
            if let Some(label) = &group.title {
                text(
                    &mut scene,
                    group.occurrence,
                    bounds.origin.offset(Point {
                        x: (bounds.size.width - label.size.width) / 2.0,
                        y: 1.0,
                    }),
                    label,
                    box_ink,
                );
            }
        }
        let frame_corner = fragment_style
            .corner_radius
            .as_ref()
            .map_or(0.0, |v| v.value);
        for (&id, &bounds) in &placement.fragments {
            let ModelObject::Event(event) = view.objects[id.0] else {
                continue;
            };
            let Some((_, fragment)) = view.model.events[event.0].kind.fragment() else {
                continue;
            };
            let first_fill = fragment
                .branches
                .first()
                .and_then(|branch| view.presentation.branch_fills.get(branch))
                .map(|fill| fill.value.into());
            let overlay_outline = foreground_fragments
                || frame_corner > 0.0
                    && fragment
                        .branches
                        .iter()
                        .skip(1)
                        .any(|branch| view.presentation.branch_fills.contains_key(branch));
            let inline = first_fill.filter(|_| frame_corner > 0.0 && !foreground_fragments);
            let shadow = fragment_style.shadow.as_ref().map_or(0.0, |v| v.value);
            let background = if foreground_fragments {
                let fill = fragment_style
                    .fill
                    .as_ref()
                    .and_then(|_| surface_fill(fragment_style, fragment_fill, None));
                fill.map(|fill| {
                    decorated_frame(
                        bounds,
                        Some(fill),
                        None,
                        None,
                        fragment_style,
                        frame_stroke_width,
                    )
                })
            } else {
                Some(decorated_box(
                    bounds,
                    fragment_fill,
                    fragment_border,
                    inline,
                    fragment_style,
                ))
            };
            let has_background = background.is_some();
            if let Some(background) = background {
                scene.items.push(
                    Item {
                        occurrence: Some(id),
                        paint: background.with_transparent_stroke(overlay_outline),
                    }
                    .with_shadow(shadow),
                );
            }
            for (index, &branch) in fragment.branches.iter().enumerate() {
                if frame_corner > 0.0 && index == 0 && !foreground_fragments {
                    continue;
                }
                let occurrence = view.branch_id(branch);
                if let (Some(placed), Some(fill)) = (
                    placement.branches.get(&occurrence),
                    view.presentation.branch_fills.get(&branch),
                ) {
                    if frame_corner > 0.0 || foreground_fragments {
                        // Intersect the actual frame contour with the branch even when
                        // the radius extends above the bottom branch.
                        let ink = Paint::frame(
                            bounds,
                            frame_corner,
                            Some(fill.value.into()),
                            fragment_border,
                        )
                        .with_transparent_stroke(true);
                        scene.items.push(Item {
                            occurrence: Some(occurrence),
                            paint: Paint::Group {
                                offset: Point::default(),
                                clip: Some(placed.bounds),
                                items: vec![Item {
                                    occurrence: Some(occurrence),
                                    paint: ink,
                                }],
                            },
                        });
                    } else {
                        let area = Rect {
                            origin: placed.bounds.origin.offset(Point { x: 0.5, y: 0.5 }),
                            size: Size {
                                width: placed.bounds.size.width - 1.0,
                                height: placed.bounds.size.height - 1.0,
                            },
                        };
                        let commands = vec![
                            PathCommand::Move(area.origin),
                            PathCommand::Line(area.origin.offset(Point {
                                x: area.size.width,
                                y: 0.0,
                            })),
                            PathCommand::Line(area.origin.offset(Point {
                                x: area.size.width,
                                y: area.size.height,
                            })),
                            PathCommand::Line(area.origin.offset(Point {
                                x: 0.0,
                                y: area.size.height,
                            })),
                            PathCommand::Close,
                        ];
                        scene.items.push(Item {
                            occurrence: Some(occurrence),
                            paint: Paint::Path {
                                commands,
                                fill: Some(fill.value.into()),
                                stroke: None,
                            },
                        });
                    }
                }
            }
            if overlay_outline && !fragment_style.has_transparent_stroke() {
                let Paint::Path { commands, .. } =
                    Paint::frame(bounds, frame_corner, None, fragment_border)
                else {
                    unreachable!("rounded frame path")
                };
                let outline = Item {
                    occurrence: Some(id),
                    paint: Paint::patterned_path(
                        commands,
                        None,
                        None,
                        Some(fragment_border),
                        fragment_style
                            .stroke_width
                            .as_ref()
                            .map_or(frame_stroke_width, |v| v.value),
                        fragment_style.dash.as_ref().and_then(|v| v.value),
                    )
                    .with_stroke_opacity(fragment_style.stroke_alpha()),
                };
                if foreground_fragments {
                    frame_foreground.push(if has_background {
                        outline
                    } else {
                        outline.with_shadow(shadow)
                    });
                } else {
                    scene.items.push(outline);
                }
            }
        }
        let separators_start = scene.items.len();
        for (&id, branch) in &placement.branches {
            if branch.operator_tab.is_some() {
                continue;
            }
            let top = branch.bounds.origin;
            if !fragment_style.has_transparent_stroke() {
                let end = Point {
                    x: top.x + branch.bounds.size.width,
                    y: top.y,
                };
                if frame_corner > 0.0
                    || fragment_style.stroke.is_some()
                    || fragment_style.stroke_width.is_some()
                    || fragment_style.dash.is_some()
                {
                    scene.items.push(Item {
                        occurrence: Some(id),
                        paint: Paint::patterned_path(
                            vec![PathCommand::Move(top), PathCommand::Line(end)],
                            None,
                            None,
                            Some(fragment_border),
                            1.0,
                            Some(diagrs_core::DashPattern::SEQUENCE),
                        )
                        .with_stroke_opacity(fragment_style.stroke_alpha()),
                    });
                } else {
                    path_with_pattern(
                        &mut scene,
                        id,
                        &[top, end],
                        Some((4.0, 0.5)),
                        false,
                        fragment_border,
                    );
                }
            }
        }
        if foreground_fragments {
            frame_foreground.extend(scene.items.drain(separators_start..));
        }
        let mut delay_gaps: Vec<_> = placement.delays.values().copied().collect();
        delay_gaps.sort_by(|a, b| a.origin.y.total_cmp(&b.origin.y));
        for participant in &measured.participants {
            let id = participant.id;
            let Some(placed) = placement.participants.get(&id) else {
                continue;
            };
            let participant_id = ParticipantId(id.0);
            if view.presentation.hidden.contains(&participant_id) {
                continue;
            }
            let style = view.presentation.participants.get(&participant_id);
            let fill = style
                .and_then(|style| style.fill.as_ref())
                .map_or(LightTheme::ELEMENT, |value| value.value.into());
            let stroke = style
                .and_then(|style| style.stroke.as_ref())
                .map_or(LightTheme::LINE, |value| value.value.into());
            let ink = style
                .and_then(|style| style.text.as_ref())
                .map_or(LightTheme::INK, |value| value.value.into());
            let [from, to] = placed.lifeline;
            for (top, bottom, delay) in vertical_spans(from.y, to.y, &delay_gaps) {
                let points = [Point { x: from.x, y: top }, Point { x: to.x, y: bottom }];
                let style = if delay {
                    &view.presentation.lifeline_delay_style
                } else {
                    &view.presentation.lifeline_style
                };
                lifeline(&mut scene, id, points, delay, style);
            }
            if let Some(event) = participant.destruction {
                let center = Point { x: to.x, y: to.y };
                paint_cross(&mut scene, event, center, 7.0, LightTheme::LINE);
            }
            let link = view.presentation.document.object_link(participant_id);
            let footbox = placed.footbox.map(|bounds| {
                let at = participant_glyph::footbox_label(
                    participant.kind,
                    placed.label,
                    participant.label.size.height,
                    placed.header,
                    bounds,
                );
                (bounds, at, true)
            });
            for (bounds, at, is_footbox) in
                std::iter::once((placed.header, placed.label, false)).chain(footbox)
            {
                let start = scene.items.len();
                participant_glyph::paint(
                    &mut scene,
                    id,
                    participant.kind,
                    bounds,
                    is_footbox,
                    fill,
                    stroke,
                    style,
                );
                text(&mut scene, Some(id), at, &participant.label, ink);
                if let Some(link) = link {
                    link_object(&mut scene, start, id, link);
                }
            }
        }
        let headings_start = scene.items.len();
        for (&id, branch) in &placement.branches {
            let Some(measured_branch) = measured.branches.get(&id) else {
                continue;
            };
            if let (Some(tab), Some(operator)) = (branch.operator_tab, &measured_branch.operator) {
                let fill = match view.objects[id.0] {
                    ModelObject::Branch(branch) => {
                        view.presentation.fragment_tab_fills.get(&branch)
                    }
                    _ => None,
                };
                paint_operator_tab(
                    &mut scene,
                    id,
                    tab,
                    operator,
                    fill.map(|fill| fill.value.into()),
                    tab_style,
                    frame_corner,
                    frame_stroke_width,
                );
            }
            if let (Some(at), Some(label)) = (branch.label, &measured_branch.label) {
                let fill = match view.objects[id.0] {
                    ModelObject::Branch(branch) => view.presentation.branch_fills.get(&branch),
                    _ => None,
                };
                let backing = fill.map_or(fragment_fill, |fill| fill.value.into());
                if !foreground_fragments
                    && (fill.is_some()
                        || (fragment_style.fill.is_none()
                            && !fragment_style
                                .transparent_fill
                                .as_ref()
                                .is_some_and(|v| v.value)))
                {
                    LightTheme::label_backing(&mut scene, id, at, label, backing);
                }
                let ink = fragment_style
                    .text
                    .as_ref()
                    .map_or(LightTheme::INK, |v| v.value.into());
                text(&mut scene, Some(id), at, label, ink);
            }
        }
        if foreground_fragments {
            frame_foreground.extend(scene.items.drain(headings_start..));
        }
        for (&id, &bounds) in &placement.activations {
            let Some((ModelObject::Activation(activation), _)) = view.association(id) else {
                continue;
            };
            if !view
                .presentation
                .hidden
                .contains(&view.model.activations[activation.0].participant)
            {
                let colors = view.presentation.activation_colors.get(&activation);
                let opacities = view
                    .presentation
                    .activation_color_opacities
                    .get(&activation);
                let color = |index: usize, fallback| {
                    colors
                        .and_then(|colors| colors[index].as_ref())
                        .map_or(fallback, |color| color.value.into())
                };
                let fill = activation_style
                    .fill
                    .as_ref()
                    .map_or(LightTheme::ACCENT, |v| v.value.into());
                let border = activation_style
                    .stroke
                    .as_ref()
                    .map_or(LightTheme::LINE, |v| v.value.into());
                let stroke = color(1, border);
                let mut style = activation_style.clone();
                if colors.is_some_and(|colors| colors[1].is_some()) {
                    style.transparent_stroke = None;
                    style.stroke_opacity = opacities.and_then(|values| values[1].clone());
                }
                let inline = colors
                    .and_then(|colors| colors[0].as_ref())
                    .map(|v| v.value.into());
                let paint = |bounds| {
                    Item {
                        occurrence: Some(id),
                        paint: decorated_box(bounds, fill, stroke, inline, &style)
                            .with_fill_opacity(
                                opacities
                                    .and_then(|values| values[0].as_ref())
                                    .map(|v| v.value),
                            ),
                    }
                    .with_shadow(activation_style.shadow.as_ref().map_or(0.0, |v| v.value))
                };
                if delay_gaps.is_empty() {
                    scene.items.push(paint(bounds));
                    continue;
                }
                for (top, bottom, delay) in vertical_spans(
                    bounds.origin.y,
                    bounds.origin.y + bounds.size.height,
                    &delay_gaps,
                ) {
                    if !delay {
                        let segment = Rect {
                            origin: Point {
                                x: bounds.origin.x,
                                y: top,
                            },
                            size: Size {
                                width: bounds.size.width,
                                height: bottom - top,
                            },
                        };
                        scene.items.push(paint(segment));
                    }
                }
            }
        }
        scene.items.extend(frame_foreground);
        for (&id, &bounds) in &placement.dividers {
            let Some(MeasuredEvent::Divider { label, .. }) = measured.events.get(&id) else {
                continue;
            };
            let middle = bounds.origin.y + bounds.size.height / 2.0;
            for y in [middle - 1.0, middle + 1.0] {
                scene.items.push(Item {
                    occurrence: Some(id),
                    paint: Paint::Path {
                        commands: vec![
                            PathCommand::Move(Point {
                                x: bounds.origin.x,
                                y,
                            }),
                            PathCommand::Line(Point {
                                x: bounds.origin.x + bounds.size.width,
                                y,
                            }),
                        ],
                        fill: None,
                        stroke: Some(LightTheme::INK),
                    },
                });
            }
            if let Some(label) = label {
                let badge = Rect {
                    origin: bounds.origin.offset(Point {
                        x: (bounds.size.width - label.size.width) / 2.0 - 4.0,
                        y: 1.0,
                    }),
                    size: Size {
                        width: label.size.width + 8.0,
                        height: bounds.size.height - 2.0,
                    },
                };
                scene.items.push(Item {
                    occurrence: Some(id),
                    paint: Paint::frame(badge, 0.0, Some(canvas), LightTheme::INK),
                });
                text(
                    &mut scene,
                    Some(id),
                    badge.origin.offset(Point { x: 4.0, y: 3.0 }),
                    label,
                    LightTheme::INK,
                );
            }
        }
        for (&id, bounds) in &placement.delays {
            if let Some(MeasuredEvent::Delay {
                label: Some(label), ..
            }) = measured.events.get(&id)
            {
                let origin = bounds.origin.offset(Point {
                    x: 0.0,
                    y: (bounds.size.height - label.size.height) / 2.0,
                });
                let ink = view
                    .presentation
                    .lifeline_delay_style
                    .text
                    .as_ref()
                    .map_or(LightTheme::INK, |v| v.value.into());
                text(&mut scene, Some(id), origin, label, ink);
            }
        }
        for (&id, placed) in &placement.messages {
            let Some((ModelObject::Event(event), _)) = view.association(id) else {
                continue;
            };
            let EventKind::Message(message) = &view.model.events[event.0].kind else {
                continue;
            };
            if [message.source, message.target]
                .iter()
                .filter_map(|endpoint| endpoint.participant())
                .any(|id| view.presentation.hidden.contains(&id))
            {
                continue;
            }
            let local = view.presentation.message_overrides.get(&event);
            if local
                .and_then(|style| style.hidden.as_ref())
                .is_some_and(|value| value.value)
            {
                continue;
            }
            let style = &view.presentation.message_style;
            let inline = view.presentation.message_strokes.get(&event);
            let stroke = inline
                .or(style.stroke.as_ref())
                .map_or(LightTheme::LINE, |value| value.value.into());
            let opacity = if inline.is_some() {
                view.presentation
                    .message_stroke_opacity
                    .get(&event)
                    .map(|v| v.value)
            } else {
                style.stroke_alpha()
            };
            let transparent =
                opacity == Some(0) || inline.is_none() && style.has_transparent_stroke();
            if !transparent {
                let dash = style
                    .dash
                    .as_ref()
                    .or_else(|| local.and_then(|style| style.dash.as_ref()))
                    .map_or_else(
                        || {
                            (message.line == LineStyle::Dashed).then(|| {
                                view.presentation
                                    .message_pattern
                                    .unwrap_or(diagrs_core::DashPattern { ink: 5.0, gap: 4.0 })
                            })
                        },
                        |dash| dash.value,
                    );
                let width = style.stroke_width.as_ref().map_or(1.0, |width| width.value);
                if let Some((&start, rest)) = placed.route.split_first() {
                    let commands = std::iter::once(PathCommand::Move(start))
                        .chain(rest.iter().copied().map(PathCommand::Line))
                        .collect();
                    scene.items.push(Item {
                        occurrence: Some(id),
                        paint: Paint::patterned_path(
                            commands,
                            None,
                            None,
                            Some(stroke),
                            width,
                            dash,
                        )
                        .with_stroke_opacity(opacity),
                    });
                }
                let heads_start = scene.items.len();
                let details = message.arrow_details;
                if let [.., previous, tip] = placed.route.as_slice() {
                    let head = details.target.unwrap_or(match message.head {
                        ArrowHead::Filled => ArrowMark::Filled,
                        ArrowHead::Open => ArrowMark::Open,
                    });
                    arrowhead(
                        &mut scene,
                        id,
                        *previous,
                        *tip,
                        head,
                        details.part,
                        details.target_circle,
                        stroke,
                    );
                }
                if let [tip, next, ..] = placed.route.as_slice() {
                    arrowhead(
                        &mut scene,
                        id,
                        *next,
                        *tip,
                        details.source,
                        details.part,
                        details.source_circle,
                        stroke,
                    );
                }
                if let Some(alpha) = opacity {
                    for item in &mut scene.items[heads_start..] {
                        if let Paint::Path {
                            commands,
                            stroke,
                            fill,
                        } = &mut item.paint
                        {
                            item.paint = Paint::Path {
                                commands: std::mem::take(commands),
                                stroke: *stroke,
                                fill: *fill,
                            }
                            .with_stroke_opacity(Some(alpha))
                            .with_fill_opacity(Some(alpha));
                        }
                    }
                }
            }
            let Some(MeasuredEvent::Message(measured_message)) = measured.events.get(&id) else {
                continue;
            };
            if let (Some(at), Some(label)) = (placed.label, &measured_message.label) {
                if let Some(background) = &view.presentation.message_background {
                    LightTheme::label_backing(&mut scene, id, at, label, background.value.into());
                }
                let ink = style
                    .text
                    .as_ref()
                    .map_or(LightTheme::INK, |value| value.value.into());
                text(&mut scene, Some(id), at, label, ink);
            }
        }
        if !view.presentation.document.annotations.is_empty() {
            let obstacles = measured.note_obstacles(placement);
            annotate_with_note_anchors(
                &mut scene,
                &view.presentation.document.annotations,
                &measured.annotations,
                &obstacles,
                &[],
                |_| None,
                |index, annotation| {
                    (view.presentation.message_notes.contains_key(&index)
                        || view.presentation.fragment_notes.contains_key(&index)
                        || !annotation.targets.is_empty()
                        || matches!(annotation.placement.as_str(), "left" | "right" | "across"))
                    .then(|| measured.note_anchor(index, placement))
                },
            );
        }
        LightTheme::styled_canvas(
            &mut scene,
            canvas,
            &view.presentation.document.canvas_decoration,
        );
        scene
    }
}

fn paragraph(text: String) -> Located<RichBlock> {
    Located::generated(RichBlock::Paragraph(vec![Located::generated(
        Inline::Text(text),
    )]))
}

fn paint_operator_tab(
    scene: &mut Scene,
    id: OccurrenceId,
    bounds: Rect,
    operator: &MeasuredText,
    inline: Option<Color>,
    style: &diagrs_core::ElementStyle,
    frame_corner: f64,
    default_stroke_width: f64,
) {
    let point = |x, y| bounds.origin.offset(Point { x, y });
    let width = bounds.size.width;
    let height = bounds.size.height;
    let radius = frame_corner.clamp(0.0, width.min(height));
    let mut outline = vec![
        PathCommand::Move(point(radius, 0.0)),
        PathCommand::Line(point(width, 0.0)),
        PathCommand::Line(point(width, height * 0.55)),
        PathCommand::Line(point(width - 8.0, height)),
        PathCommand::Line(point(0.0, height)),
    ];
    if radius > 0.0 {
        outline.push(PathCommand::Line(point(0.0, radius)));
        outline.push(PathCommand::Quad(point(0.0, 0.0), point(radius, 0.0)));
    }
    outline.push(PathCommand::Close);
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::patterned_path(
            outline,
            surface_fill(style, LightTheme::ELEMENT, inline),
            style.fill_end.filter(|_| inline.is_none()),
            (!style.has_transparent_stroke()).then(|| {
                style
                    .stroke
                    .as_ref()
                    .map_or(LightTheme::LINE, |v| v.value.into())
            }),
            style
                .stroke_width
                .as_ref()
                .map_or(default_stroke_width, |v| v.value),
            style.dash.as_ref().and_then(|v| v.value),
        )
        .with_stroke_opacity(style.stroke_alpha())
        .with_fill_opacity(
            style
                .fill_opacity
                .as_ref()
                .filter(|_| inline.is_none())
                .map(|v| v.value),
        ),
    });
    text(
        scene,
        Some(id),
        point(8.0, (height - operator.size.height) / 2.0),
        operator,
        style
            .text
            .as_ref()
            .map_or(LightTheme::INK, |v| v.value.into()),
    );
}

fn sequence_label(
    font: &Font,
    text: &str,
    size: f64,
    width: f64,
    bold_default: bool,
    style: &diagrs_core::ElementStyle,
) -> MeasuredText {
    let (bold, italic) = style
        .font_emphasis
        .as_ref()
        .map_or((bold_default, false), |v| v.value);
    let mut measured = font
        .for_run(style.font_name.as_ref().map(|v| v.value.as_str()), text)
        .measure_styled(
            text,
            style.font_size.as_ref().map_or(size, |v| v.value),
            width,
            bold,
            italic,
        );
    measured.align_lines(style.line_alignment().unwrap_or_default());
    measured.with_foreground_opacity(style.text_alpha())
}

#[allow(clippy::too_many_arguments)]
fn sequence_rich_label(
    font: &Font,
    document: &RichDocument,
    size: f64,
    width: f64,
    bold_default: bool,
    style: &diagrs_core::ElementStyle,
    sprites: &[diagrs_core::Sprite],
    default_alignment: TextAlign,
) -> MeasuredText {
    let (bold, italic) = style
        .font_emphasis
        .as_ref()
        .map_or((bold_default, false), |v| v.value);
    font.measure_rich_aligned(
        document,
        style.font_size.as_ref().map_or(size, |v| v.value),
        width,
        &TextStyle {
            bold: Some(bold),
            italic: Some(italic),
            font: style.font_name.as_ref().map(|v| v.value.clone()),
            hyperlink: style.hyperlink_paint(),
            ..TextStyle::default()
        },
        sprites,
        style.line_alignment().unwrap_or(default_alignment),
    )
    .with_foreground_opacity(style.text_alpha())
}

fn surface_fill(
    style: &diagrs_core::ElementStyle,
    fallback: Color,
    inline: Option<Color>,
) -> Option<Color> {
    inline.or_else(|| {
        (!style.transparent_fill.as_ref().is_some_and(|v| v.value))
            .then(|| style.fill.as_ref().map_or(fallback, |v| v.value.into()))
    })
}

fn decorated_box(
    bounds: Rect,
    fill: Color,
    border: Color,
    inline: Option<Color>,
    style: &diagrs_core::ElementStyle,
) -> Paint {
    let fill = surface_fill(style, fill, inline);
    decorated_frame(bounds, fill, Some(border), inline, style, 1.0)
}

fn decorated_frame(
    bounds: Rect,
    fill: Option<Color>,
    border: Option<Color>,
    inline: Option<Color>,
    style: &diagrs_core::ElementStyle,
    default_stroke_width: f64,
) -> Paint {
    let radius = style.corner_radius.as_ref().map_or(0.0, |v| v.value);
    let width = style
        .stroke_width
        .as_ref()
        .map_or(default_stroke_width, |v| v.value);
    let dash = style.dash.as_ref().and_then(|v| v.value);
    let gradient = style.fill_end.filter(|_| inline.is_none());
    let opacity = style
        .fill_opacity
        .as_ref()
        .filter(|_| inline.is_none())
        .map(|v| v.value);
    if let (Some(border), Some(fill)) = (
        border,
        fill.filter(|_| radius == 0.0 && width == 1.0 && dash.is_none() && gradient.is_none()),
    ) {
        return Paint::Box {
            bounds,
            fill,
            stroke: border,
        }
        .with_transparent_stroke(style.has_transparent_stroke())
        .with_stroke_opacity(style.stroke_alpha())
        .with_fill_opacity(opacity);
    }
    let Paint::Path { commands, .. } =
        Paint::frame(bounds, radius, fill, border.unwrap_or(LightTheme::LINE))
    else {
        unreachable!("sequence frame path")
    };
    Paint::patterned_path(
        commands,
        fill,
        gradient,
        border.filter(|_| !style.has_transparent_stroke()),
        width,
        dash,
    )
    .with_stroke_opacity(style.stroke_alpha())
    .with_fill_opacity(opacity)
}

fn lifeline(
    scene: &mut Scene,
    id: OccurrenceId,
    points: [Point; 2],
    delay: bool,
    style: &diagrs_core::ElementStyle,
) {
    if style.has_transparent_stroke() {
        return;
    }
    let color = style
        .stroke
        .as_ref()
        .map_or(LightTheme::MUTED_LINE, |v| v.value.into());
    if style.stroke_width.is_none() && style.dash.is_none() {
        let pattern = if delay { (5.0, 0.2) } else { (9.0, 5.0 / 9.0) };
        let first = scene.items.len();
        path_with_pattern(scene, id, &points, Some(pattern), false, color);
        if let Some(opacity) = style.stroke_alpha() {
            for item in &mut scene.items[first..] {
                item.paint.set_stroke_opacity(opacity);
            }
        }
        return;
    }
    let dash = style.dash.as_ref().map_or_else(
        || {
            let (ink, gap) = if delay { (1.0, 4.0) } else { (5.0, 5.0) };
            Some(diagrs_core::DashPattern { ink, gap })
        },
        |v| v.value,
    );
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::patterned_path(
            vec![PathCommand::Move(points[0]), PathCommand::Line(points[1])],
            None,
            None,
            Some(color),
            style.stroke_width.as_ref().map_or(1.0, |v| v.value),
            dash,
        )
        .with_stroke_opacity(style.stroke_alpha()),
    });
}

fn text(
    scene: &mut Scene,
    occurrence: Option<OccurrenceId>,
    origin: Point,
    label: &MeasuredText,
    fill: Color,
) {
    scene.items.push(Item {
        occurrence,
        paint: Paint::Text {
            origin,
            text: label.clone(),
            fill,
        },
    });
}

fn path(
    scene: &mut Scene,
    id: OccurrenceId,
    points: &[Point],
    dashed: bool,
    filled: bool,
    color: Color,
) {
    path_with_pattern(
        scene,
        id,
        points,
        dashed.then_some((9.0, 5.0 / 9.0)),
        filled,
        color,
    );
}

fn path_with_pattern(
    scene: &mut Scene,
    id: OccurrenceId,
    points: &[Point],
    pattern: Option<(f64, f64)>,
    filled: bool,
    color: Color,
) {
    let Some(&first) = points.first() else { return };
    let mut commands = vec![PathCommand::Move(first)];
    if let Some((minimum_step, ratio)) = pattern {
        for segment in points.windows(2) {
            let [from, to] = [segment[0], segment[1]];
            let length = (to.x - from.x).hypot(to.y - from.y);
            let step = (length / 2048.0).max(minimum_step);
            let mut start = 0.0;
            while start < length && length.is_finite() {
                let along = |distance: f64| Point {
                    x: from.x + (to.x - from.x) * distance / length,
                    y: from.y + (to.y - from.y) * distance / length,
                };
                commands.push(PathCommand::Move(along(start)));
                commands.push(PathCommand::Line(along((start + step * ratio).min(length))));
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
            fill: filled.then_some(color),
            stroke: Some(color),
        },
    });
}

fn vertical_spans(start: f64, end: f64, gaps: &[Rect]) -> Vec<(f64, f64, bool)> {
    if gaps.is_empty() {
        return vec![(start, end, false)];
    }
    let mut spans = Vec::new();
    let mut cursor = start;
    for gap in gaps {
        let top = gap.origin.y.max(cursor);
        let bottom = (gap.origin.y + gap.size.height).min(end);
        if bottom <= top {
            continue;
        }
        if top > cursor {
            spans.push((cursor, top, false));
        }
        spans.push((top, bottom, true));
        cursor = bottom;
    }
    if cursor < end {
        spans.push((cursor, end, false));
    }
    spans
}

fn paint_cross(scene: &mut Scene, id: OccurrenceId, center: Point, radius: f64, color: Color) {
    for slope in [-1.0, 1.0] {
        let offset = Point {
            x: radius,
            y: radius * slope,
        };
        path(
            scene,
            id,
            &[
                Point {
                    x: center.x - offset.x,
                    y: center.y - offset.y,
                },
                center.offset(offset),
            ],
            false,
            false,
            color,
        );
    }
}

fn arrowhead(
    scene: &mut Scene,
    id: OccurrenceId,
    previous: Point,
    mut tip: Point,
    mark: ArrowMark,
    part: ArrowPart,
    circle: bool,
    color: Color,
) {
    let dx = tip.x - previous.x;
    let dy = tip.y - previous.y;
    let length = dx.hypot(dy);
    if length <= f64::EPSILON {
        return;
    }
    if circle {
        let points: Vec<_> = (0..=16)
            .map(|step| {
                let angle = std::f64::consts::TAU * f64::from(step) / 16.0;
                tip.offset(Point {
                    x: 4.0 * angle.cos(),
                    y: 4.0 * angle.sin(),
                })
            })
            .collect();
        path(scene, id, &points, false, false, color);
        tip.x -= dx / length * 4.0;
        tip.y -= dy / length * 4.0;
    }
    match mark {
        ArrowMark::None => return,
        ArrowMark::Cross => {
            paint_cross(scene, id, tip, 4.0, color);
            return;
        }
        _ => {}
    }
    let base = Point {
        x: tip.x - dx / length * 8.0,
        y: tip.y - dy / length * 8.0,
    };
    let perpendicular = Point {
        x: -dy / length * 4.0,
        y: dx / length * 4.0,
    };
    let sides = [
        base.offset(perpendicular),
        Point {
            x: base.x - perpendicular.x,
            y: base.y - perpendicular.y,
        },
    ];
    let (upper, lower) = if sides[0].y <= sides[1].y {
        (sides[0], sides[1])
    } else {
        (sides[1], sides[0])
    };
    let (a, b) = match part {
        // Retain the established vertex order for ordinary arrows.
        ArrowPart::Full => (sides[0], sides[1]),
        ArrowPart::Upper => (upper, base),
        ArrowPart::Lower => (base, lower),
    };
    path(
        scene,
        id,
        &[a, tip, b],
        false,
        mark == ArrowMark::Filled,
        color,
    );
}
