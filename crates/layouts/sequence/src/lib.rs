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
    ParallelId, SequenceDensity, Side,
};

const BAR_WIDTH: f64 = 10.0;
const BAR_OFFSET: f64 = 5.0;
const LABEL_BAR_GAP: f64 = 6.0;
const LABEL_LOOP_GAP: f64 = 3.0;
const MIN_LOOP_LEG: f64 = 12.0;
const STROKE_ALLOWANCE: f64 = 1.0;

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
                row_gap: 7.0,
                arrow_clearance: 16.0,
                loop_height: 13.0,
                label_gap: 2.0,
                route_gap: 4.0,
                tab_extra_width: 20.0,
                tab_extra_height: 8.0,
            },
        }
    }

    fn card_width(self, label_width: f64) -> f64 {
        (label_width + 2.0 * self.card_padding_x).max(self.min_card_width)
    }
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
        let columns = Columns::new(measured, metrics)?;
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
        let bottom = layout.branch(measured.root, start, None)? + metrics.inset;
        layout.finish(bottom)?;
        Ok(LayoutOutput {
            placement: layout.placed,
            warnings: Vec::new(),
        })
    }
}

struct Columns {
    indices: HashMap<OccurrenceId, usize>,
    positions: Vec<f64>,
    right_bars: Vec<f64>,
    left_rail: f64,
    right_rail: f64,
    header_top: f64,
    header_bottom: f64,
    width: f64,
}

impl Columns {
    fn new(input: &MeasuredSequence, metrics: Metrics) -> Result<Self, LayoutIssue> {
        let depths = max_frame_depth(input)?;
        let rail_margin = metrics.margin + (depths as f64) * metrics.frame_inset + metrics.inset;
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
            .map(|participant| metrics.card_width(participant.label.size.width) / 2.0)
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
                            .max(self_message_extent(message, right_bars[a]) + metrics.inset);
                    } else {
                        let (left, right) = (a.min(b), a.max(b));
                        constraints[right].push((
                            left,
                            right_bars[left] + BAR_WIDTH / 2.0 + metrics.arrow_clearance,
                        ));
                        let lane = label_lane(left, right);
                        constraints[lane + 1].push((
                            lane,
                            width + right_bars[lane] + BAR_WIDTH / 2.0 + metrics.arrow_clearance,
                        ));
                    }
                }
                (MeasuredEndpoint::External(side), MeasuredEndpoint::Participant(_))
                | (MeasuredEndpoint::Participant(_), MeasuredEndpoint::External(side)) => {
                    let clearance = if side == Side::Left {
                        &mut external_left
                    } else {
                        &mut external_right
                    };
                    *clearance = clearance.max(width + metrics.arrow_clearance);
                }
                _ => {
                    return Err(LayoutIssue::new(
                        "A sequence message requires a participant",
                    ))
                }
            }
        }
        let tab_limit = input
            .branches
            .values()
            .filter_map(|branch| branch.operator.as_ref())
            .map(|operator| operator.size.width + metrics.tab_extra_width)
            .reduce(f64::max)
            .map_or(0.0, |width| {
                metrics.margin
                    + depths.saturating_sub(1) as f64 * metrics.frame_inset
                    + width
                    + LABEL_BAR_GAP
                    + BAR_WIDTH / 2.0
            });
        let mut positions = Vec::<f64>::with_capacity(count);
        for (index, half) in half_widths.iter().copied().enumerate() {
            let x = if index == 0 {
                (rail_margin + half.max(external_left + BAR_WIDTH / 2.0)).max(tab_limit)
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
                .max(right_bars[index] + metrics.inset)
                .max(external_right + right_bars[index])
        });
        let branch_width = input
            .branches
            .values()
            .map(|branch| {
                let tab = branch.operator.as_ref().map_or(0.0, |operator| {
                    operator.size.width + metrics.tab_extra_width + metrics.inset
                });
                let label = branch.label.as_ref().map_or(0.0, |label| label.size.width);
                tab + label + 2.0 * rail_margin
            })
            .fold(0.0, f64::max);
        let width = (right_rail + rail_margin)
            .max(branch_width)
            .max(2.0 * rail_margin + metrics.min_card_width);
        let (mut extra_left, mut extra_right, mut header_top) = (0.0_f64, 0.0_f64, metrics.margin);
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
            + 2.0 * metrics.card_padding_y;
        Ok(Self {
            indices,
            positions: positions.into_iter().map(|x| x + extra_left).collect(),
            right_bars,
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
        Ok(self.positions[participant_index(&self.indices, id)?])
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
            if let MeasuredEvent::Alternative { branches } | MeasuredEvent::Optional { branches } =
                event(input, id)?
            {
                pending.extend(branches.iter().map(|&id| (id, depth + 1)));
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

struct Layout<'a> {
    measured: &'a MeasuredSequence,
    columns: Columns,
    metrics: Metrics,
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
        let mut operator_tab = None;
        let mut label_at = None;
        if let Some((_, left)) = frame {
            if let Some(operator) = &branch.operator {
                let tab = Rect {
                    origin: Point { x: left, y: top },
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
                    x: left + operator_tab.map_or(0.0, |tab| tab.size.width) + self.metrics.inset,
                    y: top + header_gap,
                };
                y = y.max(at.y + label.size.height);
                label_at = Some(at);
            }
            y += header_gap;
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
                        y += self.metrics.row_gap.max(8.0);
                        row
                    };
                    self.placed.event_rows.insert(event_id, row);
                }
                MeasuredEvent::Annotation { height } => {
                    let row = y + self.metrics.inset;
                    self.placed.event_rows.insert(event_id, row);
                    y = row + height + self.metrics.row_gap;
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
            y += if self.measured.density == SequenceDensity::Compact {
                self.metrics.route_gap
            } else {
                self.metrics.inset
            };
            let bounds = rect(left, top, self.columns.width - left, y);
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

    fn fragment(
        &mut self,
        id: OccurrenceId,
        branches: &[OccurrenceId],
        depth: usize,
        top: f64,
    ) -> Result<f64, LayoutIssue> {
        let left = self.metrics.margin + depth as f64 * self.metrics.frame_inset;
        let mut bottom = top;
        self.placed.event_rows.insert(id, top);
        for &branch in branches {
            bottom = self.branch(branch, bottom, Some((depth, left)))?;
        }
        self.placed
            .fragments
            .insert(id, rect(left, top, self.columns.width - left, bottom));
        Ok(bottom + self.metrics.row_gap)
    }

    fn messages(&mut self, group: &[OccurrenceId], y: f64) -> Result<f64, LayoutIssue> {
        let mut bands = Vec::<LabelBand>::new();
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
            let label_center = if is_self || message.label.is_none() {
                from + width / 2.0
            } else {
                self.columns.label_center(message)?
            };
            let label = message.label.as_ref().map(|label| {
                let x = label_center - label.size.width / 2.0;
                let span = if is_self {
                    let right_bar = match message.source {
                        MeasuredEndpoint::Participant(id) => {
                            self.columns.right_bars[self.columns.indices[&id]]
                        }
                        MeasuredEndpoint::External(_) => 0.0,
                    };
                    (from, from + self_message_extent(message, right_bar))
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
            if is_self {
                lower = lower.max(self.metrics.loop_height);
            }
            items.push((id, from, to, width, is_self, label));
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
        row += self.metrics.route_gap;
        for (id, from, to, width, is_self, label) in items {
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
                vec![start, Point { x: to, y: row }]
            };
            self.placed.event_rows.insert(id, row);
            self.placed
                .messages
                .insert(id, PlacedMessage { route, label });
        }
        Ok(row + lower + self.metrics.row_gap)
    }

    fn finish(&mut self, bottom: f64) -> Result<(), LayoutIssue> {
        if !bottom.is_finite() || !self.columns.width.is_finite() {
            return Err(LayoutIssue::new(
                "Sequence layout exceeded finite coordinate range",
            ));
        }
        let header_height = self.columns.header_bottom - self.columns.header_top;
        let footbox_top = bottom + self.metrics.inset;
        let footbox_bottom = footbox_top + header_height;
        let has_footboxes = self
            .measured
            .participants
            .iter()
            .any(|participant| participant.repeat_header);
        self.placed.size = Size {
            width: self.columns.width,
            height: if has_footboxes {
                footbox_bottom
            } else {
                bottom
            } + self.metrics.margin,
        };
        for participant in &self.measured.participants {
            let id = participant.id;
            let x = self.columns.center(id)?;
            let width = self.metrics.card_width(participant.label.size.width);
            let header_top = self.columns.header_top;
            let header_bottom = self.columns.header_bottom;
            let header = rect(x - width / 2.0, header_top, x + width / 2.0, header_bottom);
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
                        Point {
                            x,
                            y: if footbox.is_some() {
                                footbox_top
                            } else {
                                bottom
                            },
                        },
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
            let bottom = end.max(top + 1.0);
            let bounds = rect(x, top, x + BAR_WIDTH, bottom);
            self.placed.activations.insert(activation.id, bounds);
            bars_by_participant
                .entry(activation.participant)
                .or_default()
                .push(ActivationGeometry { bounds, bottom });
        }
        self.anchor_messages(&bars_by_participant);
        self.clear_fragment_guards(&bars_by_participant);
        Ok(())
    }

    fn clear_fragment_guards(
        &mut self,
        bars_by_participant: &HashMap<OccurrenceId, Vec<ActivationGeometry>>,
    ) {
        let mut bars: Vec<_> = bars_by_participant.values().flatten().collect();
        bars.sort_by(|a, b| a.bounds.origin.x.total_cmp(&b.bounds.origin.x));
        let mut extra_width: f64 = 0.0;
        for (&id, branch) in &mut self.placed.branches {
            let measured = &self.measured.branches[&id];
            let (Some(at), Some(label)) = (&mut branch.label, &measured.label) else {
                continue;
            };
            let padding = measured.label_padding;
            let top = at.y - padding.height;
            let bottom = at.y + label.size.height + padding.height;
            for bar in &bars {
                let left = bar.bounds.origin.x;
                let right = left + bar.bounds.size.width;
                if bar.bounds.origin.y <= bottom + STROKE_ALLOWANCE
                    && bar.bottom >= top - STROKE_ALLOWANCE
                    && at.x - padding.width < right + LABEL_BAR_GAP
                    && at.x + label.size.width + padding.width > left - LABEL_BAR_GAP
                {
                    at.x = right + LABEL_BAR_GAP + padding.width;
                }
            }
            let frame_right = branch.bounds.origin.x + branch.bounds.size.width;
            extra_width = extra_width
                .max(at.x + label.size.width + padding.width + self.metrics.inset - frame_right);
        }
        if extra_width <= 0.0 {
            return;
        }
        self.placed.size.width += extra_width;
        for bounds in self.placed.fragments.values_mut() {
            bounds.size.width += extra_width;
        }
        for branch in self.placed.branches.values_mut() {
            branch.bounds.size.width += extra_width;
        }
        // Widen the right outside gutter with the frame. Labels already fit in its old width.
        let rail = MeasuredEndpoint::External(Side::Right);
        for (&id, placed) in &mut self.placed.messages {
            let MeasuredEvent::Message(message) = &self.measured.events[&id] else {
                continue;
            };
            if message.source == rail {
                placed.route[0].x += extra_width;
            }
            if message.target == rail {
                placed.route.last_mut().unwrap().x += extra_width;
            }
        }
    }

    fn anchor_messages(
        &mut self,
        bars_by_participant: &HashMap<OccurrenceId, Vec<ActivationGeometry>>,
    ) {
        for (&id, placed) in &mut self.placed.messages {
            let MeasuredEvent::Message(message) = &self.measured.events[&id] else {
                continue;
            };
            if message.source != message.target {
                if let [start, end] = placed.route.as_mut_slice() {
                    let forward = start.x < end.x;
                    anchor_to_bar(start, message.source, forward, bars_by_participant);
                    anchor_to_bar(end, message.target, !forward, bars_by_participant);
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

            let mut bend = turn_out.x.max(start.x.max(end.x) + MIN_LOOP_LEG);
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
                bend = bend.max(at.x + label.size.width + padding.width + LABEL_LOOP_GAP);
            }
            turn_out.x = bend;
            turn_back.x = bend;
        }
    }
}

fn anchor_to_bar(
    point: &mut Point,
    endpoint: MeasuredEndpoint,
    faces_right: bool,
    bars_by_participant: &HashMap<OccurrenceId, Vec<ActivationGeometry>>,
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
