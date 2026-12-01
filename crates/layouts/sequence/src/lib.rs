//! Built-in sequence layout for the public sequence presentation contract.

use std::collections::HashMap;

use diagrs_graphics::{
    LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, OccurrenceId,
    Point, Rect, Size,
};
use diagrs_sequence::{
    presentation::{
        MeasuredEndpoint, MeasuredEvent, MeasuredMessage, MeasuredSequence, PlacedBranch,
        PlacedMessage, PlacedParticipant, PlacedSequence,
    },
    ParallelId, Side,
};

const MARGIN: f64 = 20.0;
const FRAME_INSET: f64 = 8.0;
const INSET: f64 = 12.0;
const ARROW_CLEARANCE: f64 = 24.0;
const LOOP_HEIGHT: f64 = 16.0;
const BAR_WIDTH: f64 = 10.0;
const BAR_OFFSET: f64 = 5.0;
const LABEL_BAR_GAP: f64 = 6.0;
const LABEL_LOOP_GAP: f64 = 3.0;
const MIN_LOOP_LEG: f64 = 12.0;
const STROKE_ALLOWANCE: f64 = 1.0;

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
        let columns = Columns::new(measured, options.node_spacing.unwrap_or(72.0))?;
        let mut layout = Layout {
            measured,
            columns,
            row_gap: options.rank_spacing.unwrap_or(16.0),
            groups: measured
                .parallel_groups
                .iter()
                .map(|group| (group.id, group.events.as_slice()))
                .collect(),
            placed: PlacedSequence::default(),
        };
        let start = layout.columns.header_bottom + INSET;
        let bottom = layout.branch(measured.root, start, None)? + INSET;
        layout.finish(bottom)?;
        Ok(LayoutOutput {
            placement: layout.placed,
            warnings: Vec::new(),
        })
    }
}

struct Columns {
    centers: HashMap<OccurrenceId, f64>,
    left_rail: f64,
    right_rail: f64,
    header_top: f64,
    header_bottom: f64,
    width: f64,
}

impl Columns {
    fn new(input: &MeasuredSequence, gap: f64) -> Result<Self, LayoutIssue> {
        let depths = max_frame_depth(input)?;
        let rail_margin = MARGIN + (depths as f64) * FRAME_INSET + INSET;
        let count = input.participants.len();
        let indices: HashMap<_, _> = input
            .participants
            .iter()
            .enumerate()
            .map(|(index, participant)| (participant.id, index))
            .collect();
        let half_widths: Vec<_> = input
            .participants
            .iter()
            .map(|participant| (participant.label.size.width + 2.0 * INSET).max(56.0) / 2.0)
            .collect();
        let mut right_bars: Vec<f64> = vec![0.0; count];
        for activation in &input.activations {
            let index = participant_index(&indices, activation.participant)?;
            let clearance = BAR_WIDTH / 2.0 + BAR_OFFSET * activation.depth as f64;
            right_bars[index] = right_bars[index].max(clearance);
        }
        let mut right_clearance: Vec<f64> = vec![0.0; count];
        let mut constraints = vec![Vec::new(); count];
        let mut external_left: f64 = 0.0;
        let mut external_right: f64 = 0.0;
        for event in input.events.values() {
            let MeasuredEvent::Message(message) = event else {
                continue;
            };
            let width = message.label.as_ref().map_or(0.0, |label| label.size.width);
            match (message.source, message.target) {
                (MeasuredEndpoint::Participant(a), MeasuredEndpoint::Participant(b)) => {
                    let a = participant_index(&indices, a)?;
                    let b = participant_index(&indices, b)?;
                    if a == b {
                        right_clearance[a] = right_clearance[a]
                            .max(self_message_extent(message, right_bars[a]) + INSET);
                    } else {
                        constraints[a.max(b)].push((a.min(b), width + ARROW_CLEARANCE));
                    }
                }
                (MeasuredEndpoint::External(side), MeasuredEndpoint::Participant(_))
                | (MeasuredEndpoint::Participant(_), MeasuredEndpoint::External(side)) => {
                    let clearance = if side == Side::Left {
                        &mut external_left
                    } else {
                        &mut external_right
                    };
                    *clearance = clearance.max(width + ARROW_CLEARANCE);
                }
                _ => {
                    return Err(LayoutIssue::new(
                        "A sequence message requires a participant",
                    ))
                }
            }
        }
        let mut positions = Vec::<f64>::with_capacity(count);
        for (index, half) in half_widths.iter().copied().enumerate() {
            let x = if index == 0 {
                rail_margin + half.max(external_left)
            } else {
                let previous = index - 1;
                positions[previous]
                    + (half_widths[previous] + half + gap)
                        .max(right_clearance[previous])
                        .max(right_bars[previous] + half + INSET)
            };
            let x = constraints[index]
                .iter()
                .fold(x, |x, &(left, distance)| x.max(positions[left] + distance));
            positions.push(x);
        }
        // Widen the gaps where a box title extends past its participant columns.
        let mut box_sides = vec![(0.0_f64, 0.0_f64); count];
        for group in &input.boxes {
            let first = participant_index(&indices, group.first)?;
            let last = participant_index(&indices, group.last)?;
            let first_left = positions[first] - half_widths[first];
            let last_right = positions[last] + half_widths[last];
            let (left, right) = group.horizontal_bounds(first_left, last_right);
            box_sides[first].0 = box_sides[first].0.max(first_left - left);
            box_sides[last].1 = box_sides[last].1.max(right - last_right);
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
                .max(right_bars[index] + INSET)
                .max(external_right)
        });
        let branch_width = input
            .branches
            .values()
            .filter_map(|branch| branch.label.as_ref())
            .map(|label| label.size.width + 2.0 * rail_margin)
            .fold(0.0, f64::max);
        let width = (right_rail + rail_margin)
            .max(branch_width)
            .max(2.0 * rail_margin + 56.0);
        let (mut extra_left, mut extra_right, mut header_top) = (0.0_f64, 0.0_f64, MARGIN);
        for group in &input.boxes {
            let first = participant_index(&indices, group.first)?;
            let last = participant_index(&indices, group.last)?;
            let (left, right) = group.horizontal_bounds(
                positions[first] - half_widths[first],
                positions[last] + half_widths[last],
            );
            extra_left = extra_left.max(1.0 - left);
            extra_right = extra_right.max(right + 1.0 - width);
            header_top = header_top.max(group.heading_clearance() + 1.0);
        }
        let header_height = input
            .participants
            .iter()
            .map(|participant| participant.label.size.height)
            .fold(0.0, f64::max)
            + 2.0 * INSET;
        Ok(Self {
            centers: input
                .participants
                .iter()
                .map(|participant| participant.id)
                .zip(positions.into_iter().map(|x| x + extra_left))
                .collect(),
            left_rail: rail_margin + extra_left,
            right_rail: width - rail_margin + extra_left,
            width: width + extra_left + extra_right,
            header_top,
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
        self.centers
            .get(&id)
            .copied()
            .ok_or_else(|| LayoutIssue::new("Unknown sequence participant"))
    }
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
            if let MeasuredEvent::Alternative { branches } | MeasuredEvent::Optional { branches } =
                event(input, id)?
            {
                pending.extend(branches.iter().map(|&id| (id, depth + 1)));
            }
        }
    }
    Ok(max_depth)
}

struct Layout<'a> {
    measured: &'a MeasuredSequence,
    columns: Columns,
    row_gap: f64,
    groups: HashMap<ParallelId, &'a [OccurrenceId]>,
    placed: PlacedSequence,
}

impl Layout<'_> {
    fn branch(
        &mut self,
        id: OccurrenceId,
        mut y: f64,
        frame: Option<(usize, f64)>,
    ) -> Result<f64, LayoutIssue> {
        let branch = &self.measured.branches[&id];
        let top = y;
        let label_at = if let (Some((_, left)), Some(label)) = (frame, &branch.label) {
            let at = Point {
                x: left + INSET,
                y: y + INSET,
            };
            y = at.y + label.size.height;
            Some(at)
        } else {
            None
        };
        if frame.is_some() {
            y += INSET;
        }
        let mut preceding = None;
        let mut standalone_row = None;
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
                        y = self.messages(group, y)?;
                    }
                    preceding = Some((event_id, message));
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
                        self.placed.event_rows[&message]
                    } else {
                        let row = y;
                        standalone_row = Some(row);
                        y += self.row_gap.max(8.0);
                        row
                    };
                    self.placed.event_rows.insert(event_id, row);
                }
                MeasuredEvent::Annotation { height } => {
                    let row = y + INSET;
                    self.placed.event_rows.insert(event_id, row);
                    y = row + height + self.row_gap;
                }
                MeasuredEvent::Alternative { branches } | MeasuredEvent::Optional { branches } => {
                    let depth = frame.map_or(0, |(depth, _)| depth + 1);
                    y = self.fragment(event_id, branches, depth, y)?;
                    preceding = None;
                    standalone_row = None;
                }
            }
        }
        if let Some((_, left)) = frame {
            y += INSET;
            let bounds = rect(left, top, self.columns.width - left, y);
            self.placed.branches.insert(
                id,
                PlacedBranch {
                    bounds,
                    label: label_at,
                },
            );
        }
        Ok(y)
    }

    fn fragment(
        &mut self,
        id: OccurrenceId,
        branches: &[OccurrenceId],
        depth: usize,
        top: f64,
    ) -> Result<f64, LayoutIssue> {
        let left = MARGIN + depth as f64 * FRAME_INSET;
        let mut bottom = top;
        self.placed.event_rows.insert(id, top);
        for &branch in branches {
            bottom = self.branch(branch, bottom, Some((depth, left)))?;
        }
        self.placed
            .fragments
            .insert(id, rect(left, top, self.columns.width - left, bottom));
        Ok(bottom + self.row_gap)
    }

    fn messages(&mut self, group: &[OccurrenceId], y: f64) -> Result<f64, LayoutIssue> {
        let mut row = y;
        let mut lower: f64 = 0.0;
        let mut items = Vec::new();
        for &id in group {
            let MeasuredEvent::Message(message) = event(self.measured, id)? else {
                return Err(LayoutIssue::new(
                    "A sequence parallel group may only contain messages",
                ));
            };
            let from = self.columns.endpoint(message.source)?;
            let to = self.columns.endpoint(message.target)?;
            let is_self = message.source == message.target;
            let width = if is_self {
                loop_width(message)
            } else {
                (from - to).abs()
            };
            let label = message.label.as_ref().map(|label| {
                let origin = Point {
                    x: from.min(to) + (width - label.size.width) / 2.0,
                    y: row,
                };
                row += label.size.height + 4.0;
                origin
            });
            if is_self {
                lower = lower.max(LOOP_HEIGHT);
            }
            items.push((id, from, to, width, is_self, label));
        }
        row += 6.0;
        for (id, from, to, width, is_self, label) in items {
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
                        y: row + LOOP_HEIGHT,
                    },
                    Point {
                        x: from,
                        y: row + LOOP_HEIGHT,
                    },
                ]
            } else {
                vec![start, Point { x: to, y: row }]
            };
            self.placed.event_rows.insert(id, row);
            self.placed
                .messages
                .insert(id, PlacedMessage { route, label });
        }
        Ok(row + lower + self.row_gap)
    }

    fn finish(&mut self, bottom: f64) -> Result<(), LayoutIssue> {
        if !bottom.is_finite() || !self.columns.width.is_finite() {
            return Err(LayoutIssue::new(
                "Sequence layout exceeded finite coordinate range",
            ));
        }
        self.placed.size = Size {
            width: self.columns.width,
            height: bottom + MARGIN,
        };
        for participant in &self.measured.participants {
            let id = participant.id;
            let x = self.columns.center(id)?;
            let width = (participant.label.size.width + 2.0 * INSET).max(56.0);
            let header_top = self.columns.header_top;
            let header_bottom = self.columns.header_bottom;
            self.placed.participants.insert(
                id,
                PlacedParticipant {
                    header: rect(x - width / 2.0, header_top, x + width / 2.0, header_bottom),
                    label: Point {
                        x: x - participant.label.size.width / 2.0,
                        y: header_top
                            + (header_bottom - header_top - participant.label.size.height) / 2.0,
                    },
                    lifeline: [
                        Point {
                            x,
                            y: header_bottom,
                        },
                        Point { x, y: bottom },
                    ],
                },
            );
        }
        let mut bars_by_participant: HashMap<_, Vec<_>> = HashMap::new();
        for activation in &self.measured.activations {
            let row = |id| {
                self.placed
                    .event_rows
                    .get(&id)
                    .copied()
                    .ok_or_else(|| LayoutIssue::new("Unknown sequence activation event"))
            };
            let top = row(activation.start)?;
            let end = activation.end.map(row).transpose()?.unwrap_or(bottom);
            let x = self.columns.center(activation.participant)?
                + BAR_OFFSET * activation.depth as f64
                - BAR_WIDTH / 2.0;
            let bounds = rect(x, top, x + BAR_WIDTH, end.max(top + 1.0));
            self.placed.activations.insert(activation.id, bounds);
            bars_by_participant
                .entry(activation.participant)
                .or_default()
                .push(bounds);
        }
        self.clear_self_messages(&bars_by_participant);
        Ok(())
    }

    fn clear_self_messages(&mut self, bars_by_participant: &HashMap<OccurrenceId, Vec<Rect>>) {
        for (&id, placed) in &mut self.placed.messages {
            let MeasuredEvent::Message(message) = &self.measured.events[&id] else {
                continue;
            };
            let MeasuredEndpoint::Participant(participant) = message.source else {
                continue;
            };
            if message.source != message.target {
                continue;
            }
            let Some(bars) = bars_by_participant.get(&participant) else {
                continue;
            };
            let [start, turn_out, turn_back, end] = placed.route.as_mut_slice() else {
                continue;
            };

            // A self-call leaves the stack before its changes and returns to the stack after them.
            for bar in bars {
                let top = bar.origin.y;
                let bottom = top + bar.size.height;
                let right = bar.origin.x + bar.size.width;
                if top < start.y && start.y <= bottom {
                    start.x = start.x.max(right);
                }
                if top <= end.y && end.y < bottom {
                    end.x = end.x.max(right);
                }
            }

            let mut bend = turn_out.x.max(start.x.max(end.x) + MIN_LOOP_LEG);
            if let (Some(at), Some(label)) = (&mut placed.label, &message.label) {
                let padding = message.label_padding;
                let top = at.y - padding.height;
                let bottom = at.y + label.size.height + padding.height;
                for bar in bars {
                    if bar.origin.y <= bottom + STROKE_ALLOWANCE
                        && bar.origin.y + bar.size.height >= top - STROKE_ALLOWANCE
                    {
                        let right = bar.origin.x + bar.size.width;
                        at.x = at.x.max(right + LABEL_BAR_GAP + padding.width);
                    }
                }
                bend = bend.max(at.x + label.size.width + padding.width + LABEL_LOOP_GAP);
            }
            turn_out.x = bend;
            turn_back.x = bend;
        }
    }
}

fn loop_width(message: &MeasuredMessage) -> f64 {
    message.label.as_ref().map_or(32.0, |label| {
        let inset = message.label_padding.width + LABEL_LOOP_GAP;
        (label.size.width + 2.0 * inset).max(32.0)
    })
}

// Reserve room for the widest possible stack. The actual row geometry decides
// which bars the label and the two ends of the loop have to clear.
fn self_message_extent(message: &MeasuredMessage, right_bar: f64) -> f64 {
    if right_bar == 0.0 {
        return loop_width(message);
    }
    let label_extent = message.label.as_ref().map_or(0.0, |label| {
        LABEL_BAR_GAP + 2.0 * message.label_padding.width + label.size.width + LABEL_LOOP_GAP
    });
    loop_width(message).max(right_bar + label_extent.max(MIN_LOOP_LEG))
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
