//! Built-in sequence layout for the public sequence presentation contract.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use diagrs_core::rich_text::TextAlign;
use diagrs_graphics::{
    LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, OccurrenceId,
    Point, Rect, Size,
};
use diagrs_sequence::{
    presentation::{
        MeasuredBox, MeasuredEndpoint, MeasuredEvent, MeasuredMessage, MeasuredSequence,
        PlacedBranch, PlacedMessage, PlacedParticipant, PlacedSequence,
    },
    ParallelId, ParticipantKind, SequenceDensity, Side,
};

const BAR_WIDTH: f64 = 10.0;
const BAR_OFFSET: f64 = 5.0;
const LABEL_BAR_GAP: f64 = 6.0;
const LABEL_LOOP_GAP: f64 = 3.0;
const MIN_LOOP_LEG: f64 = 12.0;
const COMPACT_LOOP_LEG: f64 = 42.0;
const STROKE_ALLOWANCE: f64 = 1.0;
const NOTE_ROW_CLEARANCE: f64 = 8.0;

#[derive(Clone, Copy)]
struct Metrics {
    margin: f64,
    inset: f64,
    frame_inset: f64,
    card_padding_x: f64,
    card_padding_y: f64,
    min_card_width: f64,
    node_gap: f64,
    row_gap: f64,
    arrow_clearance: f64,
    loop_height: f64,
    label_gap: f64,
    route_gap: f64,
    tab_extra_width: f64,
    tab_extra_height: f64,
}

impl Metrics {
    fn for_density(density: SequenceDensity) -> Self {
        match density {
            SequenceDensity::Standard => Self {
                margin: 20.0,
                inset: 12.0,
                frame_inset: 8.0,
                card_padding_x: 12.0,
                card_padding_y: 12.0,
                min_card_width: 56.0,
                node_gap: 72.0,
                row_gap: 16.0,
                arrow_clearance: 24.0,
                loop_height: 16.0,
                label_gap: 4.0,
                route_gap: 6.0,
                tab_extra_width: 24.0,
                tab_extra_height: 12.0,
            },
            SequenceDensity::Compact => Self {
                margin: 8.0,
                inset: 6.0,
                frame_inset: 5.0,
                card_padding_x: 7.0,
                card_padding_y: 6.0,
                min_card_width: 24.0,
                node_gap: 16.0,
                row_gap: 5.0,
                arrow_clearance: 16.0,
                loop_height: 13.0,
                label_gap: 2.0,
                route_gap: 3.0,
                tab_extra_width: 20.0,
                tab_extra_height: 8.0,
            },
        }
    }
}

fn box_spans(boxes: &[MeasuredBox], lane_bounds: impl Iterator<Item = (f64, f64)>) -> Vec<Span> {
    let mut spans: Vec<_> = boxes
        .iter()
        .zip(lane_bounds)
        .map(|(group, (first, last))| {
            let (left, right) = group.horizontal_bounds(first, last);
            Span { left, right }
        })
        .collect();
    for (index, group) in boxes.iter().enumerate().rev() {
        if let Some(parent) = group.parent {
            let child = spans[index];
            spans[parent].include(Span {
                left: child.left - 6.0,
                right: child.right + 6.0,
            });
        }
    }
    spans
}

fn box_levels(boxes: &[MeasuredBox]) -> Vec<(f64, usize)> {
    let mut levels = Vec::with_capacity(boxes.len());
    for group in boxes {
        levels.push(group.parent.map_or((0.0, 0), |parent| {
            let (offset, depth) = levels[parent];
            (offset + boxes[parent].heading_clearance(), depth + 1)
        }));
    }
    levels
}

#[derive(Default)]
pub struct SequenceLayout;

impl LayoutEngine<MeasuredSequence, PlacedSequence> for SequenceLayout {
    fn capabilities(&self) -> LayoutCapabilities {
        LayoutCapabilities {
            rank_spacing: true,
            node_spacing: true,
        }
    }

    fn place(
        &self,
        measured: &MeasuredSequence,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedSequence>, LayoutIssue> {
        options.validate(self.capabilities())?;
        let mut metrics = Metrics::for_density(measured.density);
        metrics.node_gap = options.node_spacing.unwrap_or(metrics.node_gap);
        metrics.row_gap = options.rank_spacing.unwrap_or(metrics.row_gap);
        let mut blockers = BTreeMap::new();
        loop {
            let columns = Columns::new(measured, metrics, &blockers)?;
            let mut layout = Layout {
                measured,
                columns,
                metrics,
                groups: measured
                    .parallel_groups
                    .iter()
                    .map(|group| (group.id, group.events.as_slice()))
                    .collect(),
                placed: PlacedSequence::default(),
            };
            let start = layout.columns.header_bottom + metrics.inset;
            let bottom = layout.branch(measured.root, start, false)? + metrics.inset;
            layout.finish(bottom)?;
            // Parallel rows and inclined arrows can overlap bars outside the
            // authored event interval. Feed those observed obstacles back into
            // column placement. Each retry adds a previously unused blocker.
            if !layout.add_label_blockers(&mut blockers) {
                return Ok(LayoutOutput {
                    placement: layout.placed,
                    warnings: Vec::new(),
                });
            }
        }
    }
}

struct Columns {
    indices: HashMap<OccurrenceId, usize>,
    positions: Vec<f64>,
    right_bars: Vec<f64>,
    label_intervals: BTreeMap<OccurrenceId, (usize, usize)>,
    left_rail: f64,
    right_rail: f64,
    head_sizes: Vec<Size>,
    header_top: f64,
    header_height: f64,
    header_bottom: f64,
    width: f64,
}

impl Columns {
    fn new(
        input: &MeasuredSequence,
        metrics: Metrics,
        blockers: &BTreeMap<OccurrenceId, BTreeSet<usize>>,
    ) -> Result<Self, LayoutIssue> {
        let depths = max_frame_depth(input)?;
        let rail_margin = metrics.margin + (depths as f64) * metrics.frame_inset + metrics.inset;
        let count = input.participants.len();
        let indices: HashMap<_, _> = input
            .participants
            .iter()
            .enumerate()
            .map(|(index, participant)| (participant.id, index))
            .collect();
        let padding = Size {
            width: metrics.card_padding_x,
            height: metrics.card_padding_y,
        };
        let mut head_sizes: Vec<_> = input
            .participants
            .iter()
            .map(|participant| participant.head_size(padding, metrics.min_card_width))
            .collect();
        let card_height = input
            .participants
            .iter()
            .zip(&head_sizes)
            .filter(|(participant, _)| participant.kind == ParticipantKind::Participant)
            .map(|(_, size)| size.height)
            .fold(0.0, f64::max);
        for (participant, size) in input.participants.iter().zip(&mut head_sizes) {
            if participant.kind == ParticipantKind::Participant {
                size.height = card_height;
            }
        }
        let half_widths: Vec<_> = head_sizes.iter().map(|size| size.width / 2.0).collect();
        let mut right_bars: Vec<f64> = vec![0.0; count];
        for activation in &input.activations {
            let index = participant_index(&indices, activation.participant)?;
            let clearance = BAR_WIDTH / 2.0 + BAR_OFFSET * activation.depth as f64;
            right_bars[index] = right_bars[index].max(clearance);
        }
        let mut right_clearance: Vec<f64> = vec![0.0; count];
        let mut constraints = vec![Vec::new(); count];
        let mut label_intervals = BTreeMap::new();
        let mut spanning = Vec::new();
        let mut external_left: f64 = 0.0;
        let mut external_right: f64 = 0.0;
        for (&event_id, event) in &input.events {
            let MeasuredEvent::Message(message) = event else {
                continue;
            };
            let width = message.label.as_ref().map_or(0.0, |label| label.size.width);
            match (message.source, message.target) {
                (MeasuredEndpoint::Participant(a), MeasuredEndpoint::Participant(b)) => {
                    let a = participant_index(&indices, a)?;
                    let b = participant_index(&indices, b)?;
                    if a == b {
                        let inset = if input.density == SequenceDensity::Compact {
                            metrics.inset.max(BAR_WIDTH / 2.0 + LABEL_BAR_GAP)
                        } else {
                            metrics.inset
                        };
                        right_clearance[a] = right_clearance[a].max(
                            self_message_extent(message, right_bars[a], input.density) + inset,
                        );
                    } else {
                        let (left, right) = (a.min(b), a.max(b));
                        constraints[right].push((
                            left,
                            right_bars[left] + BAR_WIDTH / 2.0 + metrics.arrow_clearance,
                        ));
                        if input.message_span_labels {
                            if message.label.is_some() {
                                spanning.push((event_id, left, right, a < b, width, message));
                            }
                            continue;
                        }
                        let lane = label_lane(left, right);
                        constraints[lane + 1].push((
                            lane,
                            width + right_bars[lane] + BAR_WIDTH / 2.0 + metrics.arrow_clearance,
                        ));
                        if message.label_alignment.is_some() {
                            let created_head = |index: usize| {
                                if input.participants[index].creation == Some(event_id) {
                                    half_widths[index]
                                } else {
                                    0.0
                                }
                            };
                            constraints[right].push((
                                left,
                                width
                                    + right_bars[left].max(created_head(left))
                                    + (BAR_WIDTH / 2.0).max(created_head(right))
                                    + metrics.arrow_clearance,
                            ));
                        }
                    }
                }
                (MeasuredEndpoint::External(side), MeasuredEndpoint::Participant(id))
                | (MeasuredEndpoint::Participant(id), MeasuredEndpoint::External(side)) => {
                    let index = participant_index(&indices, id)?;
                    let head_room = if message.label_alignment.is_some()
                        && input.participants[index].creation == Some(event_id)
                    {
                        half_widths[index]
                    } else {
                        0.0
                    };
                    let clearance = if side == Side::Left {
                        &mut external_left
                    } else {
                        &mut external_right
                    };
                    *clearance = clearance.max(width + metrics.arrow_clearance + head_room);
                }
                _ => {
                    return Err(LayoutIssue::new(
                        "A sequence message requires a participant",
                    ))
                }
            }
        }
        let solve = |constraints: &[Vec<(usize, f64)>]| {
            let mut positions = Vec::<f64>::with_capacity(count);
            for (index, half) in half_widths.iter().copied().enumerate() {
                let x = if index == 0 {
                    rail_margin + half.max(external_left + BAR_WIDTH / 2.0)
                } else {
                    let previous = index - 1;
                    positions[previous]
                        + (half_widths[previous] + half + metrics.node_gap)
                            .max(right_clearance[previous])
                            .max(right_bars[previous] + half + metrics.inset)
                };
                let x = constraints[index]
                    .iter()
                    .fold(x, |x, &(left, distance)| x.max(positions[left] + distance));
                positions.push(x);
            }
            positions
        };
        // Adjacent labels establish the local spacing before wider spans
        // compete for space across several lifelines.
        let clearance = |id, left: usize, right: usize, message: &MeasuredMessage| {
            let created_head = |index: usize| {
                if input.participants[index].creation == Some(id) {
                    half_widths[index]
                } else {
                    0.0
                }
            };
            right_bars[left].max(created_head(left))
                + (BAR_WIDTH / 2.0).max(created_head(right))
                + metrics
                    .arrow_clearance
                    .max(2.0 * (LABEL_BAR_GAP + message.label_padding.width))
        };
        for &(id, left, right, _, width, message) in &spanning {
            if right == left + 1 {
                label_intervals.insert(id, (left, right));
                constraints[right].push((left, width + clearance(id, left, right, message)));
            }
        }
        let mut positions = solve(&constraints);
        let mut spans_multiple_lanes = false;
        for (id, left, right, forward, width, message) in spanning {
            if right == left + 1 {
                continue;
            }
            spans_multiple_lanes = true;
            let splits = (left + 1..right)
                .filter(|lane| blockers.get(&id).is_some_and(|lanes| lanes.contains(lane)))
                .chain(std::iter::once(right));
            let alignment = message
                .resolved_label_alignment(forward)
                .unwrap_or(TextAlign::Center);
            let mut start = left;
            let mut best = None;
            for end in splits {
                let distance = width + clearance(id, start, end, message);
                let extra = (positions[start] + distance - positions[end]).max(0.0);
                let preference = match alignment {
                    TextAlign::Left => start - left,
                    TextAlign::Right => right - end,
                    TextAlign::Center => (start + end).abs_diff(left + right),
                };
                if best.is_none_or(|(score, _, _)| (extra, preference) < score) {
                    best = Some(((extra, preference), start, (end, distance)));
                }
                start = end;
            }
            let (_, start, (end, distance)) = best.expect("message has a nonempty interval");
            label_intervals.insert(id, (start, end));
            constraints[end].push((start, distance));
        }
        if spans_multiple_lanes {
            positions = solve(&constraints);
        }
        // Widen the gaps where a box title extends past its participant columns.
        let mut box_sides = vec![(0.0_f64, 0.0_f64); count];
        let box_columns: Vec<_> = input
            .boxes
            .iter()
            .map(|group| {
                Ok((
                    participant_index(&indices, group.first)?,
                    participant_index(&indices, group.last)?,
                ))
            })
            .collect::<Result<_, LayoutIssue>>()?;
        let widths = |positions: &[f64]| {
            box_spans(
                &input.boxes,
                box_columns.iter().map(|&(first, last)| {
                    (
                        positions[first] - half_widths[first],
                        positions[last] + half_widths[last],
                    )
                }),
            )
        };
        for (&(first, last), span) in box_columns.iter().zip(widths(&positions)) {
            let first_left = positions[first] - half_widths[first];
            let last_right = positions[last] + half_widths[last];
            box_sides[first].0 = box_sides[first].0.max(first_left - span.left);
            box_sides[last].1 = box_sides[last].1.max(span.right - last_right);
        }
        let mut offset = 0.0;
        for index in 1..count {
            let (left, right) = (box_sides[index].0, box_sides[index - 1].1);
            let room = positions[index] + offset
                - positions[index - 1]
                - half_widths[index]
                - half_widths[index - 1];
            if left + right > 0.0 {
                offset += (left + right + 2.0 - room).max(0.0);
            }
            positions[index] += offset;
        }
        let right_rail = positions.last().map_or(rail_margin, |last| {
            let index = count - 1;
            last + half_widths[index]
                .max(right_clearance[index])
                .max(right_bars[index] + metrics.inset)
                .max(external_right + right_bars[index])
        });
        let event_width = input
            .events
            .values()
            .filter_map(|event| match event {
                MeasuredEvent::Delay {
                    label: Some(label), ..
                } => Some(label.size.width + 2.0 * rail_margin),
                MeasuredEvent::Divider {
                    label: Some(label), ..
                } => Some(label.size.width + 8.0 + 2.0 * rail_margin),
                _ => None,
            })
            .fold(0.0, f64::max);
        let width = (right_rail + rail_margin)
            .max(2.0 * rail_margin + metrics.min_card_width)
            .max(event_width);
        let (mut extra_left, mut extra_right, mut header_top) = (0.0_f64, 0.0_f64, metrics.margin);
        for span in widths(&positions) {
            extra_left = extra_left.max(1.0 - span.left);
            extra_right = extra_right.max(span.right + 1.0 - width);
        }
        let box_levels = box_levels(&input.boxes);
        for (group, &(offset, _)) in input.boxes.iter().zip(&box_levels) {
            header_top = header_top.max(offset + group.heading_clearance() + 1.0);
        }
        let header_height = head_sizes
            .iter()
            .map(|size| size.height)
            .fold(2.0 * metrics.card_padding_y, f64::max);
        Ok(Self {
            indices,
            positions: positions.into_iter().map(|x| x + extra_left).collect(),
            right_bars,
            label_intervals,
            left_rail: rail_margin + extra_left,
            right_rail: width - rail_margin + extra_left,
            width: width + extra_left + extra_right,
            head_sizes,
            header_top,
            header_height,
            header_bottom: header_top + header_height,
        })
    }

    fn endpoint(&self, endpoint: MeasuredEndpoint) -> Result<f64, LayoutIssue> {
        match endpoint {
            MeasuredEndpoint::Participant(id) => self.center(id),
            MeasuredEndpoint::External(Side::Left) => Ok(self.left_rail),
            MeasuredEndpoint::External(Side::Right) => Ok(self.right_rail),
        }
    }

    fn center(&self, id: OccurrenceId) -> Result<f64, LayoutIssue> {
        Ok(self.positions[participant_index(&self.indices, id)?])
    }

    fn styled_label_span(
        &self,
        measured: &MeasuredSequence,
        event: OccurrenceId,
        from: (MeasuredEndpoint, f64),
        to: (MeasuredEndpoint, f64),
    ) -> (f64, f64) {
        let [(left, x1), (right, x2)] = if from.1 <= to.1 {
            [from, to]
        } else {
            [to, from]
        };
        let face = |endpoint, toward_right| {
            let MeasuredEndpoint::Participant(participant) = endpoint else {
                return 0.0;
            };
            let index = self.indices[&participant];
            if measured.participants[index].creation == Some(event) {
                self.head_sizes[index].width / 2.0
            } else if toward_right {
                self.right_bars[index]
            } else {
                BAR_WIDTH / 2.0
            }
        };
        (x1 + face(left, true), x2 - face(right, false))
    }

    fn label_center(&self, message: &MeasuredMessage) -> Result<f64, LayoutIssue> {
        let span = match (message.source, message.target) {
            (MeasuredEndpoint::Participant(a), MeasuredEndpoint::Participant(b)) => {
                let a = participant_index(&self.indices, a)?;
                let b = participant_index(&self.indices, b)?;
                let lane = label_lane(a.min(b), a.max(b));
                (
                    self.positions[lane] + self.right_bars[lane],
                    self.positions[lane + 1] - BAR_WIDTH / 2.0,
                )
            }
            (MeasuredEndpoint::External(Side::Left), _)
            | (_, MeasuredEndpoint::External(Side::Left)) => {
                (self.left_rail, self.positions[0] - BAR_WIDTH / 2.0)
            }
            (MeasuredEndpoint::External(Side::Right), _)
            | (_, MeasuredEndpoint::External(Side::Right)) => {
                let last = self.positions.len() - 1;
                (
                    self.positions[last] + self.right_bars[last],
                    self.right_rail,
                )
            }
        };
        Ok((span.0 + span.1) / 2.0)
    }
}

fn label_lane(left: usize, right: usize) -> usize {
    left + (right - left - 1) / 2
}

fn participant_index(
    indices: &HashMap<OccurrenceId, usize>,
    id: OccurrenceId,
) -> Result<usize, LayoutIssue> {
    indices
        .get(&id)
        .copied()
        .ok_or_else(|| LayoutIssue::new("Unknown sequence participant"))
}

fn event(input: &MeasuredSequence, id: OccurrenceId) -> Result<&MeasuredEvent, LayoutIssue> {
    input
        .events
        .get(&id)
        .ok_or_else(|| LayoutIssue::new("Unknown sequence event"))
}

fn max_frame_depth(input: &MeasuredSequence) -> Result<usize, LayoutIssue> {
    let mut pending = vec![(input.root, 0_usize)];
    let mut seen = std::collections::HashSet::new();
    let mut max_depth = 0;
    while let Some((id, depth)) = pending.pop() {
        if !seen.insert(id) {
            return Err(LayoutIssue::new("Sequence branches must form a tree"));
        }
        let branch = input
            .branches
            .get(&id)
            .ok_or_else(|| LayoutIssue::new("Unknown sequence branch"))?;
        max_depth = max_depth.max(depth);
        for &id in &branch.events {
            match event(input, id)? {
                MeasuredEvent::Alternative { branches } | MeasuredEvent::Optional { branches } => {
                    pending.extend(branches.iter().map(|&id| (id, depth + 1)));
                }
                MeasuredEvent::ParallelBranches { branches } => {
                    pending.extend(branches.iter().map(|&id| (id, depth)));
                }
                _ => {}
            }
        }
    }
    Ok(max_depth)
}

#[derive(Default)]
struct LabelBand {
    height: f64,
    spans: Vec<(f64, f64)>,
}

impl LabelBand {
    fn can_fit(&self, (left, right): (f64, f64)) -> bool {
        self.spans.iter().all(|&(other_left, other_right)| {
            right + LABEL_BAR_GAP <= other_left || other_right + LABEL_BAR_GAP <= left
        })
    }
}

struct ActivationGeometry {
    bounds: Rect,
    bottom: f64,
}

impl ActivationGeometry {
    fn intersects(&self, top: f64, bottom: f64) -> bool {
        self.bounds.origin.y <= bottom + STROKE_ALLOWANCE && self.bottom >= top - STROKE_ALLOWANCE
    }
}

type Bars = HashMap<OccurrenceId, Vec<ActivationGeometry>>;

#[derive(Clone, Copy)]
struct Span {
    left: f64,
    right: f64,
}

impl Span {
    fn new(x: f64) -> Self {
        Self { left: x, right: x }
    }

    fn of(rect: Rect) -> Self {
        Self {
            left: rect.origin.x,
            right: rect.origin.x + rect.size.width,
        }
    }

    fn include(&mut self, other: Self) {
        self.left = self.left.min(other.left);
        self.right = self.right.max(other.right);
    }

    fn union(a: Option<Self>, b: Option<Self>) -> Option<Self> {
        match (a, b) {
            (Some(mut a), Some(b)) => {
                a.include(b);
                Some(a)
            }
            _ => a.or(b),
        }
    }

    fn apply(self, rect: &mut Rect) {
        rect.origin.x = self.left;
        rect.size.width = self.right - self.left;
    }
}

struct Layout<'a> {
    measured: &'a MeasuredSequence,
    columns: Columns,
    metrics: Metrics,
    groups: HashMap<ParallelId, &'a [OccurrenceId]>,
    placed: PlacedSequence,
}

impl Layout<'_> {
    fn branch(&mut self, id: OccurrenceId, mut y: f64, framed: bool) -> Result<f64, LayoutIssue> {
        let branch = &self.measured.branches[&id];
        let top = y;
        let mut operator_tab = None;
        let mut label_at = None;
        if framed {
            if let Some(operator) = &branch.operator {
                let tab = Rect {
                    origin: Point { x: 0.0, y: top },
                    size: Size {
                        width: operator.size.width + self.metrics.tab_extra_width,
                        height: operator.size.height + self.metrics.tab_extra_height,
                    },
                };
                y = tab.origin.y + tab.size.height;
                operator_tab = Some(tab);
            }
            let header_gap =
                if branch.operator.is_none() && self.measured.density == SequenceDensity::Compact {
                    self.metrics.inset / 2.0
                } else {
                    self.metrics.inset
                };
            if let Some(label) = &branch.label {
                let at = Point {
                    x: operator_tab.map_or(0.0, |tab| tab.size.width) + self.metrics.inset,
                    y: top + header_gap,
                };
                y = y.max(at.y + label.size.height);
                label_at = Some(at);
            }
            y += header_gap;
        }
        let mut preceding = None;
        let mut preceding_row = None;
        let mut standalone_row = None;
        let mut message_band_top = [None; 2];
        for &event_id in &branch.events {
            match event(self.measured, event_id)? {
                MeasuredEvent::Message(message) => {
                    if !self.placed.event_rows.contains_key(&event_id) {
                        let group = match message.parallel {
                            Some(group) => *self.groups.get(&group).ok_or_else(|| {
                                LayoutIssue::new("Unknown sequence parallel group")
                            })?,
                            None => std::slice::from_ref(&event_id),
                        };
                        if group.first() != Some(&event_id) {
                            return Err(LayoutIssue::new("Missing sequence parallel group anchor"));
                        }
                        message_band_top = [(group.len() == 1).then_some(y); 2];
                        y = self.messages(group, y)?;
                    }
                    preceding = Some((event_id, message));
                    preceding_row = Some(self.placed.event_rows[&event_id]);
                    standalone_row = None;
                }
                MeasuredEvent::Activation { participant } => {
                    let endpoint = MeasuredEndpoint::Participant(*participant);
                    let attached = preceding.filter(|(id, message)| {
                        let group_continues = message
                            .parallel
                            .and_then(|group| self.groups.get(&group))
                            .is_some_and(|group| group.last() != Some(id));
                        group_continues || message.source == endpoint || message.target == endpoint
                    });
                    let row = if let Some(row) = standalone_row {
                        row
                    } else if let Some((message, _)) = attached {
                        self.lifetime_row(message, *participant)
                    } else {
                        let row = y;
                        standalone_row = Some(row);
                        y += self.metrics.row_gap.max(8.0);
                        row
                    };
                    self.placed.event_rows.insert(event_id, row);
                }
                MeasuredEvent::Annotation {
                    height,
                    message,
                    side,
                } => {
                    let row = if let Some(message) = message {
                        let arrow = *self.placed.event_rows.get(message).ok_or_else(|| {
                            LayoutIssue::new(
                                "Sequence note refers to a message without a placed row",
                            )
                        })?;
                        if self.measured.density == SequenceDensity::Compact {
                            // Side notes can share the message band. Keep the note out of
                            // preceding rows even when its body is taller than the label.
                            let side_index = side.map(|side| usize::from(side == Side::Right));
                            let top = side_index.and_then(|index| message_band_top[index].take());
                            let top = top.unwrap_or(y) + NOTE_ROW_CLEARANCE;
                            let top = top.max(arrow - height / 2.0);
                            y = y.max(top + height + self.metrics.row_gap.max(5.0));
                            self.placed.event_rows.insert(event_id, top + height / 2.0);
                            continue;
                        }
                        arrow
                    } else {
                        y + self.metrics.inset
                    };
                    self.placed.event_rows.insert(event_id, row);
                    y = y.max(row) + height + self.metrics.row_gap;
                }
                MeasuredEvent::Divider { height, .. } => {
                    let row = y + self.metrics.inset;
                    let left = self.metrics.margin;
                    self.placed.event_rows.insert(event_id, row);
                    self.placed.dividers.insert(
                        event_id,
                        Rect {
                            origin: Point { x: left, y: row },
                            size: Size {
                                width: self.columns.width - 2.0 * left,
                                height: *height,
                            },
                        },
                    );
                    y = row + height + self.metrics.row_gap;
                    preceding = None;
                    preceding_row = None;
                    standalone_row = None;
                }
                MeasuredEvent::Delay { label, height } => {
                    let row = y + self.metrics.inset;
                    let width = label.as_ref().map_or(0.0, |label| label.size.width);
                    let left = (self.columns.width - width) / 2.0;
                    self.placed.event_rows.insert(event_id, row);
                    self.placed.delays.insert(
                        event_id,
                        Rect {
                            origin: Point { x: left, y: row },
                            size: Size {
                                width,
                                height: *height,
                            },
                        },
                    );
                    y = row + height + self.metrics.row_gap;
                    preceding = None;
                    preceding_row = None;
                    standalone_row = None;
                }
                MeasuredEvent::Alternative { branches } | MeasuredEvent::Optional { branches } => {
                    let start = if self.measured.parallel_fragments.contains(&event_id) {
                        preceding_row.unwrap_or(y)
                    } else {
                        y
                    };
                    y = y.max(self.fragment(event_id, branches, start)?);
                    preceding_row = Some(start);
                    preceding = None;
                    standalone_row = None;
                }
                MeasuredEvent::ParallelBranches { branches } => {
                    let start = if self.measured.parallel_fragments.contains(&event_id) {
                        preceding_row.unwrap_or(y)
                    } else {
                        y
                    };
                    self.placed.event_rows.insert(event_id, start);
                    y = y.max(self.parallel_branches(branches, start)?);
                    preceding_row = Some(start);
                    preceding = None;
                    standalone_row = None;
                }
            }
        }
        if framed {
            y += if self.measured.density == SequenceDensity::Compact {
                self.metrics.route_gap
            } else {
                self.metrics.inset
            };
            let bounds = rect(0.0, top, 0.0, y);
            self.placed.branches.insert(
                id,
                PlacedBranch {
                    bounds,
                    operator_tab,
                    label: label_at,
                },
            );
        }
        Ok(y)
    }

    fn parallel_branches(
        &mut self,
        branches: &[OccurrenceId],
        top: f64,
    ) -> Result<f64, LayoutIssue> {
        let single_messages: Option<Vec<_>> = branches
            .iter()
            .map(|branch| {
                let [id] = self.measured.branches[branch].events.as_slice() else {
                    return None;
                };
                matches!(
                    self.measured.events.get(id),
                    Some(MeasuredEvent::Message(_))
                )
                .then_some(*id)
            })
            .collect();
        if let Some(messages) = single_messages {
            return self.messages(&messages, top);
        }
        let mut bottom = top;
        for &branch in branches {
            bottom = bottom.max(self.branch(branch, top, false)?);
        }
        Ok(bottom)
    }

    fn fragment(
        &mut self,
        id: OccurrenceId,
        branches: &[OccurrenceId],
        top: f64,
    ) -> Result<f64, LayoutIssue> {
        let mut bottom = top;
        self.placed.event_rows.insert(id, top);
        for &branch in branches {
            bottom = self.branch(branch, bottom, true)?;
        }
        self.placed
            .fragments
            .insert(id, rect(0.0, top, 0.0, bottom));
        Ok(bottom + self.metrics.row_gap)
    }

    fn messages(&mut self, group: &[OccurrenceId], y: f64) -> Result<f64, LayoutIssue> {
        let mut bands = Vec::<LabelBand>::new();
        let mut lower: f64 = 0.0;
        let mut clearance_above: f64 = 0.0;
        let mut items = Vec::new();
        for &id in group {
            let MeasuredEvent::Message(message) = event(self.measured, id)? else {
                return Err(LayoutIssue::new(
                    "A sequence parallel group may only contain messages",
                ));
            };
            let mut from = self.columns.endpoint(message.source)?;
            let mut to = self.columns.endpoint(message.target)?;
            if message.short {
                let length = message.label.as_ref().map_or(0.0, |label| label.size.width)
                    + self.metrics.arrow_clearance;
                let direction = (to - from).signum();
                if matches!(message.source, MeasuredEndpoint::External(_)) {
                    from = to - direction * length;
                } else if matches!(message.target, MeasuredEndpoint::External(_)) {
                    to = from + direction * length;
                }
            }
            let is_self = message.source == message.target;
            let slope = if is_self {
                0.0
            } else {
                f64::from(message.inclination)
            };
            for (endpoint, drop) in [(message.source, 0.0), (message.target, slope)] {
                if let MeasuredEndpoint::Participant(participant) = endpoint {
                    let index = self.columns.indices[&participant];
                    if self.measured.participants[index].creation == Some(id) {
                        let half_height = self.columns.head_sizes[index].height / 2.0;
                        lower = lower.max(drop + half_height);
                        clearance_above = clearance_above.max(half_height - drop);
                    }
                }
            }
            let width = if is_self {
                loop_width(message, self.measured.density)
            } else {
                (from - to).abs()
            };
            let label_center = if is_self || message.label.is_none() {
                from + width / 2.0
            } else if message.short {
                (from + to) / 2.0
            } else {
                self.columns.label_center(message)?
            };
            let label = message.label.as_ref().map(|label| {
                let x = if is_self && self.measured.density == SequenceDensity::Compact {
                    from + LABEL_BAR_GAP + message.label_padding.width
                } else if let Some(&(left, right)) = self.columns.label_intervals.get(&id) {
                    let endpoint = |lane: usize| {
                        (
                            MeasuredEndpoint::Participant(self.measured.participants[lane].id),
                            self.columns.positions[lane],
                        )
                    };
                    let (left, right) = self.columns.styled_label_span(
                        self.measured,
                        id,
                        endpoint(left),
                        endpoint(right),
                    );
                    let inset = LABEL_BAR_GAP + message.label_padding.width;
                    let alignment = message
                        .resolved_label_alignment(from <= to)
                        .unwrap_or(TextAlign::Center);
                    left + inset + alignment.offset(right - left - 2.0 * inset, label.size.width)
                } else if let Some(alignment) = message
                    .resolved_label_alignment(from <= to)
                    .filter(|_| !is_self)
                {
                    let (left, right) = if message.short {
                        (from.min(to), from.max(to))
                    } else {
                        self.columns.styled_label_span(
                            self.measured,
                            id,
                            (message.source, from),
                            (message.target, to),
                        )
                    };
                    let inset = (self.metrics.arrow_clearance / 2.0)
                        .min(((right - left - label.size.width) / 2.0).max(0.0));
                    left + inset + alignment.offset(right - left - 2.0 * inset, label.size.width)
                } else {
                    label_center - label.size.width / 2.0
                };
                let span = if is_self {
                    let right_bar = match message.source {
                        MeasuredEndpoint::Participant(id) => {
                            self.columns.right_bars[self.columns.indices[&id]]
                        }
                        MeasuredEndpoint::External(_) => 0.0,
                    };
                    (
                        from,
                        from + self_message_extent(message, right_bar, self.measured.density),
                    )
                } else {
                    let padding = message.label_padding.width;
                    (x - padding, x + label.size.width + padding)
                };
                let band = if self.measured.density == SequenceDensity::Compact {
                    bands
                        .iter()
                        .position(|band| band.can_fit(span))
                        .unwrap_or(bands.len())
                } else {
                    bands.len()
                };
                if band == bands.len() {
                    bands.push(LabelBand::default());
                }
                bands[band].spans.push(span);
                bands[band].height = bands[band].height.max(label.size.height);
                (x, band)
            });
            lower = lower.max(if is_self {
                self.metrics.loop_height
            } else {
                slope
            });
            items.push((id, from, to, width, is_self, label, slope));
        }
        let mut row = y;
        let label_rows: Vec<_> = bands
            .iter()
            .map(|band| {
                let at = row;
                row += band.height + self.metrics.label_gap;
                at
            })
            .collect();
        row += self.metrics.route_gap.max(clearance_above);
        for (id, from, to, width, is_self, label, slope) in items {
            let label = label.map(|(x, band)| Point {
                x,
                y: label_rows[band],
            });
            let start = Point { x: from, y: row };
            let route = if is_self {
                vec![
                    start,
                    Point {
                        x: from + width,
                        y: row,
                    },
                    Point {
                        x: from + width,
                        y: row + self.metrics.loop_height,
                    },
                    Point {
                        x: from,
                        y: row + self.metrics.loop_height,
                    },
                ]
            } else {
                vec![
                    start,
                    Point {
                        x: to,
                        y: row + slope,
                    },
                ]
            };
            self.placed.event_rows.insert(id, row);
            self.placed
                .messages
                .insert(id, PlacedMessage { route, label });
        }
        Ok(row + lower + self.metrics.row_gap)
    }

    fn lifetime_row(&self, event: OccurrenceId, participant: OccurrenceId) -> f64 {
        if let Some(MeasuredEvent::Message(message)) = self.measured.events.get(&event) {
            if message.inclination > 0
                && message.source != message.target
                && message.target == MeasuredEndpoint::Participant(participant)
            {
                if let Some(end) = self.placed.messages[&event].route.last() {
                    return end.y;
                }
            }
        }
        self.placed.event_rows[&event]
    }

    fn finish(&mut self, bottom: f64) -> Result<(), LayoutIssue> {
        if !bottom.is_finite() || !self.columns.width.is_finite() {
            return Err(LayoutIssue::new(
                "Sequence layout exceeded finite coordinate range",
            ));
        }
        let head_top = |height| self.columns.header_top + (self.columns.header_height - height);
        let footbox_top = bottom + self.metrics.inset;
        let footbox_height = self
            .measured
            .participants
            .iter()
            .zip(&self.columns.head_sizes)
            .filter(|(participant, _)| participant.repeat_header)
            .map(|(_, size)| self.columns.header_bottom - head_top(size.height))
            .reduce(f64::max);
        let box_levels = box_levels(&self.measured.boxes);
        let max_depth = box_levels
            .iter()
            .map(|&(_, depth)| depth)
            .max()
            .unwrap_or(0);
        const BOX_BOTTOM_STEP: f64 = 4.0;
        self.placed.size = Size {
            width: self.columns.width,
            height: footbox_height.map_or(bottom, |height| footbox_top + height)
                + self.metrics.margin
                + BOX_BOTTOM_STEP * max_depth as f64,
        };
        for (participant, &size) in self
            .measured
            .participants
            .iter()
            .zip(&self.columns.head_sizes)
        {
            let id = participant.id;
            let x = self.columns.center(id)?;
            let header_bottom = participant
                .creation
                .map_or(self.columns.header_bottom, |event| {
                    self.lifetime_row(event, id) + size.height / 2.0
                });
            let top = header_bottom - size.height;
            let header = rect(
                x - size.width / 2.0,
                top,
                x + size.width / 2.0,
                header_bottom,
            );
            let footbox = participant.repeat_header.then(|| Rect {
                origin: Point {
                    x: header.origin.x,
                    y: footbox_top,
                },
                size: header.size,
            });
            self.placed.participants.insert(
                id,
                PlacedParticipant {
                    header,
                    footbox,
                    label: participant.label_origin(header, x),
                    lifeline: [
                        Point {
                            x,
                            y: header_bottom,
                        },
                        Point {
                            x,
                            y: participant.destruction.map_or(
                                if footbox.is_some() {
                                    footbox_top
                                } else {
                                    bottom
                                },
                                |event| self.lifetime_row(event, id),
                            ),
                        },
                    ],
                },
            );
        }
        let mut bars_by_participant = Bars::new();
        for activation in &self.measured.activations {
            let row = |id| {
                self.placed
                    .event_rows
                    .contains_key(&id)
                    .then(|| self.lifetime_row(id, activation.participant))
                    .ok_or_else(|| LayoutIssue::new("Unknown sequence activation event"))
            };
            let top = row(activation.start)?;
            let end = activation.end.map(row).transpose()?.unwrap_or(bottom);
            let x = self.columns.center(activation.participant)?
                + BAR_OFFSET * activation.depth as f64
                - BAR_WIDTH / 2.0;
            let bottom = end.max(top + 1.0);
            let bounds = rect(x, top, x + BAR_WIDTH, bottom);
            self.placed.activations.insert(activation.id, bounds);
            bars_by_participant
                .entry(activation.participant)
                .or_default()
                .push(ActivationGeometry { bounds, bottom });
        }
        let spans = box_spans(
            &self.measured.boxes,
            self.measured.boxes.iter().map(|group| {
                let first = self.placed.participants[&group.first].header;
                let last = self.placed.participants[&group.last].header;
                (first.origin.x, last.origin.x + last.size.width)
            }),
        );
        let header_top = self
            .placed
            .participants
            .values()
            .map(|participant| participant.header.origin.y)
            .fold(f64::INFINITY, f64::min);
        self.placed.boxes = spans
            .into_iter()
            .zip(box_levels)
            .zip(&self.measured.boxes)
            .map(|((span, (offset, depth)), group)| {
                rect(
                    span.left,
                    if max_depth > 0 {
                        1.0 + offset
                    } else {
                        header_top - group.heading_clearance()
                    },
                    span.right,
                    self.placed.size.height - 6.0 - BOX_BOTTOM_STEP * depth as f64,
                )
            })
            .collect();
        self.anchor_messages(&bars_by_participant);
        self.fit_fragments(&bars_by_participant);
        Ok(())
    }

    fn fit_fragments(&mut self, bars_by_participant: &Bars) {
        if self.placed.fragments.is_empty() {
            return;
        }
        let notes = self.measured.note_horizontal_bounds(&self.placed);
        let mut contents = HashMap::new();
        self.collect_contents(
            self.measured.root,
            &notes,
            bars_by_participant,
            &mut contents,
        );

        let mut bars: Vec<_> = bars_by_participant.values().flatten().collect();
        bars.sort_by(|a, b| a.bounds.origin.x.total_cmp(&b.bounds.origin.x));
        let fallback = self
            .columns
            .positions
            .first()
            .copied()
            .unwrap_or(self.columns.left_rail);
        let mut canvas = Span {
            left: self.metrics.margin,
            right: self.placed.size.width - self.metrics.margin,
        };
        for &id in &self.measured.branches[&self.measured.root].events {
            if let Some(frame) = self.fit_fragment(id, fallback, &contents, &bars) {
                canvas.include(frame);
            }
        }
        self.placed.size.width = canvas.right - canvas.left + 2.0 * self.metrics.margin;
        self.shift_horizontal(self.metrics.margin - canvas.left);
    }

    fn collect_contents(
        &self,
        branch: OccurrenceId,
        notes: &BTreeMap<OccurrenceId, (f64, f64)>,
        bars: &Bars,
        contents: &mut HashMap<OccurrenceId, Option<Span>>,
    ) -> Option<Span> {
        self.measured.branches[&branch]
            .events
            .iter()
            .fold(None, |span, &id| {
                let item = match &self.measured.events[&id] {
                    MeasuredEvent::Message(message) => {
                        let placed = &self.placed.messages[&id];
                        let row = self.placed.event_rows[&id];
                        let mut bounds = Span::new(placed.route[0].x);
                        for point in &placed.route {
                            bounds.include(Span::new(point.x));
                        }
                        for endpoint in [message.source, message.target] {
                            if let MeasuredEndpoint::Participant(participant) = endpoint {
                                bounds.include(self.participant_span(participant, row, bars));
                            }
                        }
                        if let (Some(at), Some(label)) = (placed.label, &message.label) {
                            bounds.include(Span {
                                left: at.x - message.label_padding.width,
                                right: at.x + label.size.width + message.label_padding.width,
                            });
                        }
                        Some(bounds)
                    }
                    MeasuredEvent::Activation { participant } => {
                        Some(self.participant_span(*participant, self.placed.event_rows[&id], bars))
                    }
                    MeasuredEvent::Annotation { .. } => {
                        notes.get(&id).map(|&(left, right)| Span { left, right })
                    }
                    MeasuredEvent::Divider { label, .. } => label.as_ref().map(|label| {
                        let bounds = self.placed.dividers[&id];
                        let center = bounds.origin.x + bounds.size.width / 2.0;
                        let half = label.size.width / 2.0 + 4.0;
                        Span {
                            left: center - half,
                            right: center + half,
                        }
                    }),
                    MeasuredEvent::Delay { label, .. } => label.as_ref().map(|_| {
                        let bounds = self.placed.delays[&id];
                        Span {
                            left: bounds.origin.x,
                            right: bounds.origin.x + bounds.size.width,
                        }
                    }),
                    MeasuredEvent::Alternative { branches }
                    | MeasuredEvent::Optional { branches }
                    | MeasuredEvent::ParallelBranches { branches } => {
                        let nested = branches.iter().fold(None, |span, &branch| {
                            Span::union(span, self.collect_contents(branch, notes, bars, contents))
                        });
                        contents.insert(id, nested);
                        nested
                    }
                };
                Span::union(span, item)
            })
    }

    fn participant_span(&self, participant: OccurrenceId, row: f64, bars: &Bars) -> Span {
        let mut span = Span::new(self.columns.positions[self.columns.indices[&participant]]);
        if let Some(placed) = self.placed.participants.get(&participant) {
            let header = placed.header;
            if row >= header.origin.y && row <= header.origin.y + header.size.height {
                span.include(Span::of(header));
            }
        }
        for bar in bars.get(&participant).into_iter().flatten() {
            if bar.bounds.origin.y <= row && row <= bar.bottom {
                span.include(Span::of(bar.bounds));
            }
        }
        span
    }

    fn padded_frame(&self, span: Span, padding: f64) -> Span {
        let lanes = &self.columns.positions;
        let before = lanes.partition_point(|&x| x < span.left);
        let after = lanes.partition_point(|&x| x <= span.right);
        let mut left = span.left - padding;
        let mut right = span.right + padding;
        if let Some(previous) = before.checked_sub(1) {
            left = left.max((lanes[previous] + STROKE_ALLOWANCE).min(span.left));
        }
        if let Some(next) = lanes.get(after) {
            right = right.min((next - STROKE_ALLOWANCE).max(span.right));
        }
        Span { left, right }
    }

    fn fit_fragment(
        &mut self,
        id: OccurrenceId,
        fallback: f64,
        contents: &HashMap<OccurrenceId, Option<Span>>,
        bars: &[&ActivationGeometry],
    ) -> Option<Span> {
        let branches = match &self.measured.events[&id] {
            MeasuredEvent::Alternative { branches } | MeasuredEvent::Optional { branches } => {
                branches
            }
            MeasuredEvent::ParallelBranches { branches } => {
                return branches
                    .iter()
                    .flat_map(|branch| &self.measured.branches[branch].events)
                    .fold(None, |extent, &event| {
                        Span::union(extent, self.fit_fragment(event, fallback, contents, bars))
                    });
            }
            _ => return None,
        };
        // Empty fragments inherit their surrounding lane without pulling a populated
        // parent frame toward an unrelated participant.
        let content = contents[&id].unwrap_or_else(|| Span::new(fallback));
        let padding = self.metrics.inset + self.metrics.frame_inset;
        let mut frame = self.padded_frame(content, padding);
        for &branch in branches {
            for &child in &self.measured.branches[&branch].events {
                if let Some(nested) = self.fit_fragment(child, content.left, contents, bars) {
                    frame.include(self.padded_frame(nested, self.metrics.frame_inset));
                }
            }
        }

        let header = self.fit_frame_header(frame, branches, bars);
        frame.include(header);
        for &id in branches {
            let branch = self.placed.branches.get_mut(&id).unwrap();
            let measured = &self.measured.branches[&id];
            if let Some(tab) = &mut branch.operator_tab {
                tab.origin.x = frame.left;
            }
            if let (Some(at), Some(label)) = (&mut branch.label, &measured.label) {
                at.x = guard_x(*at, frame.left, label.size, measured.label_padding, bars);
            }
        }
        frame.apply(self.placed.fragments.get_mut(&id).unwrap());
        for branch in branches {
            frame.apply(&mut self.placed.branches.get_mut(branch).unwrap().bounds);
        }
        Some(frame)
    }

    fn fit_frame_header(
        &self,
        frame: Span,
        branches: &[OccurrenceId],
        bars: &[&ActivationGeometry],
    ) -> Span {
        let header = self.frame_header_at(frame.left, branches, bars);
        let lanes = &self.columns.positions;
        let after = lanes.partition_point(|&x| x <= frame.right);
        let Some(next) = lanes.get(after) else {
            return header;
        };
        let limit = next - STROKE_ALLOWANCE;
        if header.right <= limit {
            return header;
        }

        // If a header would cross the next unrelated lane, use the space on
        // the left of the content before widening the fragment to the right.
        let before = lanes.partition_point(|&x| x < frame.left);
        let left_limit = match before.checked_sub(1) {
            Some(previous) => lanes[previous] + STROKE_ALLOWANCE,
            None => self.metrics.margin,
        };
        let mut best = header;
        if left_limit < frame.left {
            let end_column = |right: f64| {
                lanes.partition_point(|&x| x < right.max(frame.right) + STROKE_ALLOWANCE)
            };
            let shifted_left = (frame.left - (header.right - limit)).max(left_limit);
            for left in [shifted_left, left_limit] {
                let candidate = self.frame_header_at(left, branches, bars);
                if candidate.left >= left_limit
                    && end_column(candidate.right) < end_column(best.right)
                {
                    best = candidate;
                }
            }
        }
        best
    }

    fn frame_header_at(
        &self,
        mut left: f64,
        branches: &[OccurrenceId],
        bars: &[&ActivationGeometry],
    ) -> Span {
        if !self.measured.foreground_fragments {
            for tab in branches
                .iter()
                .filter_map(|id| self.placed.branches[id].operator_tab)
            {
                // Keep a live bar from painting over an underlaid operator tab.
                for bar in bars.iter().rev() {
                    let edge = bar.bounds.origin.x;
                    let right = edge + bar.bounds.size.width;
                    if bar.intersects(tab.origin.y, tab.origin.y + tab.size.height)
                        && left < right + LABEL_BAR_GAP
                        && left + tab.size.width > edge - LABEL_BAR_GAP
                    {
                        left = edge - LABEL_BAR_GAP - tab.size.width;
                    }
                }
            }
        }
        let mut right = left;
        for &id in branches {
            let branch = &self.placed.branches[&id];
            let measured = &self.measured.branches[&id];
            if let Some(tab) = branch.operator_tab {
                right = right.max(left + tab.size.width + self.metrics.inset);
            }
            if let (Some(at), Some(label)) = (branch.label, &measured.label) {
                let padding = measured.label_padding;
                let x = guard_x(at, left, label.size, padding, bars);
                right = right.max(x + label.size.width + padding.width + self.metrics.inset);
            }
        }
        Span { left, right }
    }

    fn shift_horizontal(&mut self, dx: f64) {
        if dx == 0.0 {
            return;
        }
        for participant in self.placed.participants.values_mut() {
            participant.header.origin.x += dx;
            participant.label.x += dx;
            if let Some(footbox) = &mut participant.footbox {
                footbox.origin.x += dx;
            }
            for point in &mut participant.lifeline {
                point.x += dx;
            }
        }
        for message in self.placed.messages.values_mut() {
            for point in &mut message.route {
                point.x += dx;
            }
            if let Some(label) = &mut message.label {
                label.x += dx;
            }
        }
        for branch in self.placed.branches.values_mut() {
            branch.bounds.origin.x += dx;
            if let Some(tab) = &mut branch.operator_tab {
                tab.origin.x += dx;
            }
            if let Some(label) = &mut branch.label {
                label.x += dx;
            }
        }
        for bounds in self
            .placed
            .fragments
            .values_mut()
            .chain(self.placed.activations.values_mut())
            .chain(self.placed.delays.values_mut())
            .chain(self.placed.dividers.values_mut())
            .chain(&mut self.placed.boxes)
        {
            bounds.origin.x += dx;
        }
    }

    fn anchor_messages(&mut self, bars_by_participant: &Bars) {
        for (&id, placed) in &mut self.placed.messages {
            let MeasuredEvent::Message(message) = &self.measured.events[&id] else {
                continue;
            };
            if message.source != message.target {
                if let [start, end] = placed.route.as_mut_slice() {
                    let original = [start.x, end.x];
                    let forward = start.x < end.x;
                    for (point, endpoint, toward_right) in [
                        (&mut *start, message.source, forward),
                        (&mut *end, message.target, !forward),
                    ] {
                        if let MeasuredEndpoint::Participant(participant) = endpoint {
                            let index = self.columns.indices[&participant];
                            if self.measured.participants[index].creation == Some(id) {
                                let half_width = self.columns.head_sizes[index].width / 2.0;
                                point.x += if toward_right {
                                    half_width
                                } else {
                                    -half_width
                                };
                                continue;
                            }
                        }
                        anchor_to_bar(point, endpoint, toward_right, bars_by_participant);
                    }
                    if message.short && message.label_alignment.is_some() {
                        let shift = if matches!(message.source, MeasuredEndpoint::External(_)) {
                            let shift = end.x - original[1];
                            start.x += shift;
                            shift
                        } else {
                            let shift = start.x - original[0];
                            end.x += shift;
                            shift
                        };
                        if let Some(label) = &mut placed.label {
                            label.x += shift;
                        }
                    }
                }
                continue;
            }
            let MeasuredEndpoint::Participant(participant) = message.source else {
                continue;
            };
            let Some(bars) = bars_by_participant.get(&participant) else {
                continue;
            };
            let [start, turn_out, turn_back, end] = placed.route.as_mut_slice() else {
                continue;
            };

            // A self-call leaves the stack before its changes and returns to the stack after them.
            for bar in bars {
                let top = bar.bounds.origin.y;
                let bottom = bar.bottom;
                let right = bar.bounds.origin.x + bar.bounds.size.width;
                if top < start.y && start.y <= bottom {
                    start.x = start.x.max(right);
                }
                if top <= end.y && end.y < bottom {
                    end.x = end.x.max(right);
                }
            }

            let leg = if self.measured.density == SequenceDensity::Compact {
                COMPACT_LOOP_LEG
            } else {
                MIN_LOOP_LEG
            };
            let mut bend = turn_out.x.max(start.x.max(end.x) + leg);
            if let (Some(at), Some(label)) = (&mut placed.label, &message.label) {
                let padding = message.label_padding;
                let top = at.y - padding.height;
                let bottom = at.y + label.size.height + padding.height;
                for bar in bars {
                    if bar.bounds.origin.y <= bottom + STROKE_ALLOWANCE
                        && bar.bottom >= top - STROKE_ALLOWANCE
                    {
                        let right = bar.bounds.origin.x + bar.bounds.size.width;
                        at.x = at.x.max(right + LABEL_BAR_GAP + padding.width);
                    }
                }
                if self.measured.density != SequenceDensity::Compact {
                    bend = bend.max(at.x + label.size.width + padding.width + LABEL_LOOP_GAP);
                }
            }
            turn_out.x = bend;
            turn_back.x = bend;
        }
    }

    fn add_label_blockers(&self, blockers: &mut BTreeMap<OccurrenceId, BTreeSet<usize>>) -> bool {
        if self.columns.label_intervals.is_empty() || self.measured.activations.is_empty() {
            return false;
        }
        let mut bars = vec![Vec::new(); self.columns.positions.len()];
        for activation in &self.measured.activations {
            bars[self.columns.indices[&activation.participant]]
                .push(self.placed.activations[&activation.id]);
        }
        let mut changed = false;
        for (&id, &(left, right)) in &self.columns.label_intervals {
            let MeasuredEvent::Message(message) = &self.measured.events[&id] else {
                continue;
            };
            let (Some(at), Some(label)) = (self.placed.messages[&id].label, &message.label) else {
                continue;
            };
            let padding = message.label_padding;
            for (lane, bars) in bars.iter().enumerate().take(right).skip(left + 1) {
                if bars.iter().any(|bar| {
                    bar.origin.x <= at.x + label.size.width + padding.width + LABEL_BAR_GAP
                        && bar.origin.x + bar.size.width >= at.x - padding.width - LABEL_BAR_GAP
                        && bar.origin.y
                            <= at.y + label.size.height + padding.height + STROKE_ALLOWANCE
                        && bar.origin.y + bar.size.height
                            >= at.y - padding.height - STROKE_ALLOWANCE
                }) {
                    changed |= blockers.entry(id).or_default().insert(lane);
                }
            }
        }
        changed
    }
}

fn guard_x(
    at: Point,
    frame_left: f64,
    size: Size,
    padding: Size,
    bars: &[&ActivationGeometry],
) -> f64 {
    let mut x = at.x + frame_left;
    let top = at.y - padding.height;
    let bottom = at.y + size.height + padding.height;
    for bar in bars {
        let left = bar.bounds.origin.x;
        let right = left + bar.bounds.size.width;
        if bar.intersects(top, bottom)
            && x - padding.width < right + LABEL_BAR_GAP
            && x + size.width + padding.width > left - LABEL_BAR_GAP
        {
            x = right + LABEL_BAR_GAP + padding.width;
        }
    }
    x
}

fn anchor_to_bar(
    point: &mut Point,
    endpoint: MeasuredEndpoint,
    faces_right: bool,
    bars_by_participant: &Bars,
) {
    let MeasuredEndpoint::Participant(id) = endpoint else {
        return;
    };
    let Some(bars) = bars_by_participant.get(&id) else {
        return;
    };
    // A horizontal message coincides with both starts and ends of activations on its row.
    if let Some(bar) = bars
        .iter()
        .filter(|bar| bar.bounds.origin.y <= point.y && point.y <= bar.bottom)
        .max_by(|a, b| a.bounds.origin.x.total_cmp(&b.bounds.origin.x))
    {
        point.x = bar.bounds.origin.x
            + if faces_right {
                bar.bounds.size.width
            } else {
                0.0
            };
    }
}

fn loop_width(message: &MeasuredMessage, density: SequenceDensity) -> f64 {
    if density == SequenceDensity::Compact {
        return COMPACT_LOOP_LEG;
    }
    message.label.as_ref().map_or(32.0, |label| {
        let inset = message.label_padding.width + LABEL_LOOP_GAP;
        (label.size.width + 2.0 * inset).max(32.0)
    })
}

// Reserve room for the widest possible stack. The actual row geometry decides
// which bars the label and the two ends of the loop have to clear.
fn self_message_extent(message: &MeasuredMessage, right_bar: f64, density: SequenceDensity) -> f64 {
    if density == SequenceDensity::Compact {
        let label_extent = message.label.as_ref().map_or(0.0, |label| {
            LABEL_BAR_GAP + 2.0 * message.label_padding.width + label.size.width
        });
        return right_bar + label_extent.max(COMPACT_LOOP_LEG);
    }
    if right_bar == 0.0 {
        return loop_width(message, density);
    }
    let label_extent = message.label.as_ref().map_or(0.0, |label| {
        LABEL_BAR_GAP + 2.0 * message.label_padding.width + label.size.width + LABEL_LOOP_GAP
    });
    loop_width(message, density).max(right_bar + label_extent.max(MIN_LOOP_LEG))
}

fn rect(left: f64, top: f64, right: f64, bottom: f64) -> Rect {
    Rect {
        origin: Point { x: left, y: top },
        size: Size {
            width: right - left,
            height: bottom - top,
        },
    }
}
