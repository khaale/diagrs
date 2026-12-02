//! Compact top-to-bottom placement of ordered Activity flows.

use diagrs_behavioral::activity::presentation::{
    Glyph, Measured, PlacedFlow, PlacedNode, Placement,
};
use diagrs_graphics::{
    LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, Point, Rect, Size,
};

const MARGIN: f64 = 10.0;
const SIDE_CLEARANCE: f64 = 8.0;
const GUARD_OFFSET: f64 = 5.0;
const RETURN_GAP: f64 = 14.0;

pub struct ActivityLayout;

impl LayoutEngine<Measured, Placement> for ActivityLayout {
    fn capabilities(&self) -> LayoutCapabilities {
        LayoutCapabilities {
            rank_spacing: true,
            node_spacing: true,
        }
    }

    fn place(
        &self,
        measured: &Measured,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<Placement>, LayoutIssue> {
        options.validate(self.capabilities())?;
        let tracks = Tracks::new(measured)?;
        let placement = tracks.place(
            measured,
            options.rank_spacing.unwrap_or(20.0).max(16.0),
            options
                .node_spacing
                .unwrap_or(22.0)
                .max(2.0 * SIDE_CLEARANCE),
        );
        if !placement.size.width.is_finite() || !placement.size.height.is_finite() {
            return Err(LayoutIssue::new(
                "Activity layout exceeds finite canvas bounds",
            ));
        }
        Ok(LayoutOutput {
            placement,
            warnings: Vec::new(),
        })
    }
}

/// A decision divides its lane between ordered exits. A merge spans its
/// incoming lanes, returning a complete pair of branches to their center.
#[derive(Clone, Copy)]
struct Lane {
    left: f64,
    right: f64,
}

impl Lane {
    const FULL: Self = Self {
        left: 0.0,
        right: 1.0,
    };

    fn center(self) -> f64 {
        (self.left + self.right) / 2.0
    }

    fn part(self, index: usize, total: usize) -> Self {
        let step = (self.right - self.left) / total as f64;
        Self {
            left: self.left + step * index as f64,
            right: self.left + step * (index + 1) as f64,
        }
    }

    fn joined(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            right: self.right.max(other.right),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Slot {
    Node(usize),
    Track(usize),
}

struct Cell {
    slot: Slot,
    lane: f64,
    left: f64,
    right: f64,
    x: f64,
}

#[derive(Default)]
struct Row {
    cells: Vec<Cell>,
    height: f64,
    guards: f64,
    top: f64,
}

impl Row {
    fn cell(&self, slot: Slot) -> &Cell {
        self.cells
            .iter()
            .find(|cell| cell.slot == slot)
            .expect("known rank slot")
    }

    fn bottom(&self) -> f64 {
        self.top + self.height
    }

    fn center(&self) -> f64 {
        self.top + self.height / 2.0
    }
}

struct Tracks {
    ranks: Vec<usize>,
    rows: Vec<Row>,
    incoming: Vec<usize>,
    left_returns: Vec<bool>,
}

impl Tracks {
    fn new(measured: &Measured) -> Result<Self, LayoutIssue> {
        let count = measured.nodes.len();
        let mut outgoing = vec![Vec::new(); count];
        let mut incoming = vec![0; count];
        for (index, edge) in measured.flows.iter().enumerate() {
            if edge.from.0 >= count || edge.to.0 >= count {
                return Err(LayoutIssue::new("Activity flow references an absent node"));
            }
            outgoing[edge.from.0].push(index);
            if edge.from.0 < edge.to.0 {
                incoming[edge.to.0] += 1;
            }
        }

        let mut lanes = vec![None::<Lane>; count];
        let mut ranks = vec![0; count];
        let mut rows = Vec::<Row>::new();
        let mut flow_lanes = vec![Lane::FULL; measured.flows.len()];
        let mut left_returns = vec![false; measured.flows.len()];
        for (index, node) in measured.nodes.iter().enumerate() {
            let lane = lanes[index].unwrap_or_else(|| {
                ranks[index] = rows.len();
                Lane::FULL
            });
            let rank = ranks[index];
            rows.resize_with(rows.len().max(rank + 1), Row::default);
            let row = &mut rows[rank];
            row.height = row.height.max(node.size.height);
            row.cells.push(Cell {
                slot: Slot::Node(index),
                lane: lane.center(),
                left: node.size.width / 2.0,
                right: node.size.width / 2.0,
                x: 0.0,
            });
            let edges = &outgoing[index];
            for (order, &edge) in edges.iter().enumerate() {
                let child = measured.flows[edge].to.0;
                // Returning flows keep their position in the authored exits.
                // Only forward flows influence rank and lane propagation.
                if child <= index {
                    left_returns[edge] = node.glyph == Glyph::Decision && order < edges.len() / 2;
                    continue;
                }
                let part = lane.part(order, edges.len());
                flow_lanes[edge] = part;
                lanes[child] = Some(lanes[child].map_or(part, |previous| previous.joined(part)));
                let overlaps_exit = edges
                    .iter()
                    .any(|&other| other != edge && measured.flows[other].to.0 == child);
                let distance = if overlaps_exit
                    || (node.glyph == Glyph::Decision
                        && measured.nodes[child].glyph == Glyph::Merge)
                {
                    2 // Leave separate tracks for exits to the same target.
                } else {
                    1
                };
                ranks[child] = ranks[child].max(rank + distance);
            }
        }

        let mut tracks = Self {
            ranks,
            rows,
            incoming,
            left_returns,
        };
        for (index, flow) in measured.flows.iter().enumerate() {
            let [from, to] = [tracks.ranks[flow.from.0], tracks.ranks[flow.to.0]];
            if flow.from.0 >= flow.to.0 {
                continue;
            }
            let guard = flow.label.as_ref().map(|label| label.size);
            for rank in from + 1..to {
                tracks.rows[rank].cells.push(Cell {
                    slot: Slot::Track(index),
                    lane: flow_lanes[index].center(),
                    left: 0.0,
                    right: 0.0,
                    x: 0.0,
                });
            }
            if let Some(size) = guard {
                tracks.rows[from].guards = tracks.rows[from].guards.max(size.height);
                let slot = if from + 1 == to {
                    Slot::Node(flow.to.0)
                } else {
                    Slot::Track(index)
                };
                let cell = tracks.rows[from + 1]
                    .cells
                    .iter_mut()
                    .find(|cell| cell.slot == slot)
                    .expect("forward flow has a slot on the next rank");
                cell.right = cell.right.max(GUARD_OFFSET + size.width);
            }
        }
        Ok(tracks)
    }

    fn place(mut self, measured: &Measured, rank_gap: f64, lane_gap: f64) -> Placement {
        let mut lanes: Vec<_> = self
            .rows
            .iter()
            .flat_map(|row| row.cells.iter().map(|cell| cell.lane))
            .collect();
        lanes.sort_by(f64::total_cmp);
        lanes.dedup();

        // Use the narrowest common lane pitch that clears nodes and guard
        // text sharing a rank. The spacings also leave room for side ports.
        let column = |lane: f64| {
            lanes
                .binary_search_by(|value| value.total_cmp(&lane))
                .expect("known lane")
        };
        let mut pitch: f64 = 0.0;
        for row in &mut self.rows {
            row.cells
                .sort_by(|left, right| left.lane.total_cmp(&right.lane));
            for pair in row.cells.windows(2) {
                let distance = column(pair[1].lane) - column(pair[0].lane);
                if distance > 0 {
                    pitch = pitch.max((pair[0].right + lane_gap + pair[1].left) / distance as f64);
                }
            }
        }

        // A narrow or empty branch still needs room to leave a decision
        // through its own side. Reserve that room between the adjacent ranks.
        for (index, edge) in measured.flows.iter().enumerate() {
            let [from, to] = [self.ranks[edge.from.0], self.ranks[edge.to.0]];
            if edge.from.0 >= edge.to.0 {
                continue;
            }
            let track = Slot::Track(index);
            for (endpoint, rank, adjacent) in
                [(edge.from.0, from, from + 1), (edge.to.0, to, to - 1)]
            {
                let use_side = if rank == from {
                    measured.nodes[endpoint].glyph == Glyph::Decision
                } else {
                    self.incoming[endpoint] > 1
                };
                if !use_side {
                    continue;
                }
                let nearby = if adjacent == to {
                    Slot::Node(edge.to.0)
                } else if adjacent == from {
                    Slot::Node(edge.from.0)
                } else {
                    track
                };
                let node = self.rows[rank].cell(Slot::Node(endpoint));
                let next = self.rows[adjacent].cell(nearby);
                let distance = column(node.lane).abs_diff(column(next.lane));
                if distance > 0 {
                    pitch = pitch.max((node.left + SIDE_CLEARANCE) / distance as f64);
                }
            }
        }

        let mut min_x: f64 = 0.0;
        let mut max_x: f64 = 0.0;
        let mut y = MARGIN;
        for row in &mut self.rows {
            row.top = y;
            y = row.bottom() + rank_gap.max(row.guards + 14.0);
            let mut right = f64::NEG_INFINITY;
            for cell in &mut row.cells {
                cell.x = (column(cell.lane) as f64 * pitch).max(right + lane_gap + cell.left);
                right = cell.x + cell.right;
                min_x = min_x.min(cell.x - cell.left);
                max_x = max_x.max(right);
            }
        }

        let left_clearance: f64 = measured
            .flows
            .iter()
            .zip(&self.left_returns)
            .filter(|(_, left)| **left)
            .map(|(edge, _)| RETURN_GAP + guard_width(edge.label.as_ref().map(|label| label.size)))
            .sum();
        let offset = MARGIN - min_x + left_clearance;
        let mut placed = Placement::default();
        for row in &mut self.rows {
            let center_y = row.center();
            for cell in &mut row.cells {
                cell.x += offset;
                if let Slot::Node(index) = cell.slot {
                    let node = &measured.nodes[index];
                    let label = node
                        .label
                        .as_ref()
                        .map_or(Size::default(), |label| label.size);
                    placed.nodes.insert(
                        node.id,
                        PlacedNode {
                            bounds: Rect {
                                origin: Point {
                                    x: cell.x - node.size.width / 2.0,
                                    y: center_y - node.size.height / 2.0,
                                },
                                size: node.size,
                            },
                            label: Point {
                                x: node.label_x(cell.x, label.width),
                                y: center_y - label.height / 2.0 + node.label_offset_y,
                            },
                        },
                    );
                }
            }
        }

        let mut left = MARGIN + left_clearance;
        let mut right = max_x + offset;
        let mut guard_right = right;
        let bottom = self.rows.last().map_or(MARGIN, Row::bottom);
        let mut extra_bottom = 0.0_f64;
        for (index, edge) in measured.flows.iter().enumerate() {
            let [from, to] = [self.ranks[edge.from.0], self.ranks[edge.to.0]];
            let [source, target] =
                [edge.from.0, edge.to.0].map(|node| placed.nodes[&measured.nodes[node].id].bounds);
            let guard = edge.label.as_ref().map(|text| text.size);
            let mut flow = if edge.from.0 < edge.to.0 {
                let exit_side = measured.nodes[edge.from.0].glyph == Glyph::Decision;
                let entry_side = self.incoming[edge.to.0] > 1;
                self.forward(index, from..to, [source, target], [exit_side, entry_side])
            } else {
                let on_left = self.left_returns[index];
                let outer = if on_left {
                    let outer = left - RETURN_GAP;
                    left = outer - guard_width(guard);
                    outer
                } else {
                    let outer = right + RETURN_GAP;
                    right = outer + guard_width(guard);
                    outer
                };
                let exit_side = measured.nodes[edge.from.0].glyph == Glyph::Decision;
                self.returning([from, to], [source, target], outer, exit_side, guard)
            };
            flow.route.dedup();
            if let (Some(size), Some(label)) = (guard, flow.label) {
                guard_right = guard_right.max(label.x + size.width);
                extra_bottom = extra_bottom.max(label.y + size.height - bottom);
            } else {
                flow.label = None;
            }
            placed.flows.insert(edge.id, flow);
        }
        placed.size = Size {
            width: right.max(guard_right) + MARGIN,
            height: bottom + extra_bottom + MARGIN,
        };
        placed
    }

    fn returning(
        &self,
        [from, to]: [usize; 2],
        [source, target]: [Rect; 2],
        outer: f64,
        exit_side: bool,
        guard: Option<Size>,
    ) -> PlacedFlow {
        let below = self.rows[from].bottom() + 8.0;
        let mut route = Vec::new();
        let departure_y = if exit_side {
            let port = horizontal_port(source, outer);
            route.push(port);
            if self.rows[from].cells.len() == 1 {
                port.y
            } else {
                let x = escape(port, outer);
                route.extend([at(x, port.y), at(x, below)]);
                below
            }
        } else {
            route.extend([
                at(center_x(source), source.origin.y + source.size.height),
                at(center_x(source), below),
            ]);
            below
        };
        route.push(at(outer, departure_y));

        let above = self.rows[to].top - 6.0;
        if from == to {
            route.extend([
                at(outer, above),
                at(center_x(target), above),
                at(center_x(target), target.origin.y),
            ]);
        } else {
            let port = horizontal_port(target, outer);
            if self.rows[to].cells.len() == 1 {
                route.push(at(outer, port.y));
            } else {
                let x = escape(port, outer);
                route.extend([at(outer, above), at(x, above), at(x, port.y)]);
            }
            route.push(port);
        }

        PlacedFlow {
            route,
            label: guard.map(|size| {
                let x = if outer < center_x(source) {
                    outer - GUARD_OFFSET - size.width
                } else {
                    outer + GUARD_OFFSET
                };
                at(x, (departure_y - size.height - 2.0).max(MARGIN))
            }),
        }
    }

    fn forward(
        &self,
        index: usize,
        ranks: std::ops::Range<usize>,
        [source, target]: [Rect; 2],
        [exit_side, entry_side]: [bool; 2],
    ) -> PlacedFlow {
        let (from, to) = (ranks.start, ranks.end);
        let mut xs = Vec::with_capacity(to - from + 1);
        xs.push(center_x(source));
        for row in &self.rows[from + 1..to] {
            xs.push(row.cell(Slot::Track(index)).x);
        }
        xs.push(center_x(target));
        let next = xs[1];
        let previous = xs[xs.len() - 2];
        let side_exit = exit_side.then(|| side(source, next)).flatten();
        let side_entry = entry_side.then(|| side(target, previous)).flatten();
        let mut route = Vec::new();
        if let Some(port) = side_exit {
            let x = if self.rows[from].cells.len() == 1 {
                next
            } else {
                escape(port, next)
            };
            route.extend([port, at(x, port.y)]);
            xs[0] = x;
        } else {
            route.push(at(xs[0], source.origin.y + source.size.height));
        }
        let last = xs.len() - 1;
        if let Some(port) = side_entry {
            xs[last] = if self.rows[to].cells.len() == 1 && side_exit.is_none() {
                previous
            } else {
                escape(port, previous)
            };
        }
        for (row, pair) in self.rows[ranks].iter().zip(xs.windows(2)) {
            let channel = row.bottom() + 8.0;
            route.extend([at(pair[0], channel), at(pair[1], channel)]);
        }
        if let Some(port) = side_entry {
            route.extend([at(xs[last], port.y), port]);
        } else {
            route.push(at(xs[last], target.origin.y));
        }
        let label_x = if to == from + 1 && side_entry.is_some() {
            xs[last]
        } else {
            next
        };
        PlacedFlow {
            route,
            label: Some(at(label_x + GUARD_OFFSET, self.rows[from].bottom() + 10.0)),
        }
    }
}

fn at(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn center_x(bounds: Rect) -> f64 {
    bounds.origin.x + bounds.size.width / 2.0
}

/// Use a side only when the adjacent lane leaves room for the arrowhead.
fn side(bounds: Rect, toward: f64) -> Option<Point> {
    let left = bounds.origin.x;
    let right = left + bounds.size.width;
    let y = bounds.origin.y + bounds.size.height / 2.0;
    if toward <= left - SIDE_CLEARANCE + 1e-8 {
        Some(at(left, y))
    } else if toward >= right + SIDE_CLEARANCE - 1e-8 {
        Some(at(right, y))
    } else {
        None
    }
}

fn horizontal_port(bounds: Rect, toward: f64) -> Point {
    let x = if toward < center_x(bounds) {
        bounds.origin.x
    } else {
        bounds.origin.x + bounds.size.width
    };
    at(x, bounds.origin.y + bounds.size.height / 2.0)
}

fn guard_width(guard: Option<Size>) -> f64 {
    guard.map_or(0.0, |size| GUARD_OFFSET + size.width)
}

fn escape(port: Point, toward: f64) -> f64 {
    port.x + (toward - port.x).signum() * SIDE_CLEARANCE
}
