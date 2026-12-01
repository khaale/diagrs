//! Obstacle-aware route refinement after ELK has fixed nodes and port anchors.

use std::{
    cmp::Ordering,
    collections::{BTreeSet, BinaryHeap},
};

use diagrs_graphics::{OccurrenceId as Id, Point, Rect, Size};
use diagrs_structural::presentation::{MeasuredGraph, PlacedGraph, Side, LABEL_INSET};

use super::{close, Axis};

const CLEARANCE: f64 = 3.0;
const TERMINAL_GAP: f64 = 8.0;
const TURN_COST: f64 = 14.0;
// A very large graph can still use the placement and routes returned by ELK.
const MAX_GRID_POINTS: usize = 60_000;

#[derive(Clone, Copy)]
struct Obstacle {
    bounds: Rect,
    kind: ObstacleKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ObstacleKind {
    Solid,
    /// Only endpoint shapes may be crossed by their own terminal stub.
    Shape(Id),
    EdgeLabel(Id),
}

#[derive(Clone, Copy)]
struct Terminal {
    anchor: Point,
    stub: Point,
    axis: Axis,
}

fn padded(bounds: Rect, clearance: f64) -> Rect {
    Rect {
        origin: bounds.origin.offset(Point {
            x: -clearance,
            y: -clearance,
        }),
        size: Size {
            width: bounds.size.width + 2.0 * clearance,
            height: bounds.size.height + 2.0 * clearance,
        },
    }
}

fn right(rect: Rect) -> f64 {
    rect.origin.x + rect.size.width
}

fn bottom(rect: Rect) -> f64 {
    rect.origin.y + rect.size.height
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

fn axis(a: Point, b: Point) -> Axis {
    if (b.y - a.y).abs() > (b.x - a.x).abs() {
        Axis::Vertical
    } else {
        Axis::Horizontal
    }
}

fn hits(a: Point, b: Point, rect: Rect) -> bool {
    a.x.max(b.x) > rect.origin.x
        && a.x.min(b.x) < right(rect)
        && a.y.max(b.y) > rect.origin.y
        && a.y.min(b.y) < bottom(rect)
}

fn overlaps(a: Rect, b: Rect) -> bool {
    hits(
        a.origin,
        Point {
            x: right(a),
            y: bottom(a),
        },
        b,
    )
}

fn clear(a: Point, b: Point, obstacles: &[Obstacle]) -> bool {
    obstacles.iter().all(|item| !hits(a, b, item.bounds))
}

fn obstacles(graph: &MeasuredGraph, placed: &PlacedGraph) -> Vec<Obstacle> {
    let containers: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    let mut result = Vec::new();
    for node in &graph.nodes {
        let geometry = &placed.nodes[&node.id];
        if !containers.contains(&node.id) {
            result.push(Obstacle {
                bounds: padded(geometry.bounds, CLEARANCE),
                kind: ObstacleKind::Shape(node.id),
            });
        } else if let Some(size) = node.component_symbol {
            // Reserve the header's UML badge separately from the heading.
            let bounds = geometry.bounds;
            let origin = bounds.origin.offset(Point {
                x: bounds.size.width - LABEL_INSET - size.width,
                y: LABEL_INSET,
            });
            result.push(Obstacle {
                bounds: padded(Rect { origin, size }, CLEARANCE),
                kind: ObstacleKind::Solid,
            });
        }
        // Container walls are permeable. Headings and external glyph labels are not.
        if containers.contains(&node.id) || node.interface_diameter.is_some() {
            result.extend(
                geometry
                    .labels
                    .iter()
                    .zip(&node.labels)
                    .map(|(&origin, label)| Obstacle {
                        bounds: padded(
                            Rect {
                                origin,
                                size: label.size,
                            },
                            CLEARANCE,
                        ),
                        kind: ObstacleKind::Solid,
                    }),
            );
        }
    }
    for port in &graph.ports {
        let geometry = &placed.ports[&port.id];
        result.push(Obstacle {
            bounds: padded(geometry.bounds, CLEARANCE),
            kind: ObstacleKind::Shape(port.id),
        });
        result.push(Obstacle {
            bounds: padded(
                Rect {
                    origin: geometry.label,
                    size: port.label.size,
                },
                CLEARANCE,
            ),
            kind: ObstacleKind::Solid,
        });
    }
    result
}

fn terminal(
    id: Id,
    anchor: Point,
    adjacent: Point,
    graph: &MeasuredGraph,
    placed: &PlacedGraph,
    obstacles: &[Obstacle],
) -> Option<Terminal> {
    let port = graph.ports.iter().find(|port| port.id == id);
    let direction = port.map_or_else(
        || match axis(anchor, adjacent) {
            Axis::Horizontal if adjacent.x < anchor.x => Side::West,
            Axis::Horizontal => Side::East,
            Axis::Vertical if adjacent.y < anchor.y => Side::North,
            Axis::Vertical => Side::South,
        },
        |port| port.side.value,
    );
    let owner = port.map_or(id, |port| port.owner);
    let owner_bounds = placed.nodes.get(&owner)?.bounds;
    // For circle contacts the anchor may sit inside the glyph's enclosing box.
    let stub = match direction {
        Side::West => Point {
            x: anchor.x.min(owner_bounds.origin.x + CLEARANCE) - TERMINAL_GAP,
            ..anchor
        },
        Side::East => Point {
            x: anchor.x.max(right(owner_bounds) - CLEARANCE) + TERMINAL_GAP,
            ..anchor
        },
        Side::North => Point {
            y: anchor.y.min(owner_bounds.origin.y + CLEARANCE) - TERMINAL_GAP,
            ..anchor
        },
        Side::South => Point {
            y: anchor.y.max(bottom(owner_bounds) - CLEARANCE) + TERMINAL_GAP,
            ..anchor
        },
    };
    obstacles
        .iter()
        .all(|item| {
            item.kind == ObstacleKind::Shape(owner)
                || item.kind == ObstacleKind::Shape(id)
                || !hits(anchor, stub, item.bounds)
        })
        .then_some(Terminal {
            anchor,
            stub,
            axis: axis(anchor, stub),
        })
}

pub(super) fn refine(graph: &MeasuredGraph, placed: &mut PlacedGraph) {
    // Preserve native routes as a fallback whenever endpoint or label clearance
    // cannot be maintained within the existing viewport.
    let mut obstacles = obstacles(graph, placed);
    let containers: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    let borders: Vec<_> = graph
        .nodes
        .iter()
        .filter(|node| containers.contains(&node.id) && !node.labels.is_empty())
        .map(|node| placed.nodes[&node.id].bounds)
        .collect();
    for edge in &graph.edges {
        if let (Some(text), Some(origin)) = (
            &edge.label,
            placed.edges.get(&edge.id).and_then(|route| route.label),
        ) {
            obstacles.push(Obstacle {
                bounds: padded(
                    Rect {
                        origin,
                        size: text.size,
                    },
                    CLEARANCE,
                ),
                kind: ObstacleKind::EdgeLabel(edge.id),
            });
        }
    }
    let mut used = Vec::new();
    for edge in &graph.edges {
        let Some(native) = placed.edges.get(&edge.id) else {
            continue;
        };
        obstacles.retain(|item| item.kind != ObstacleKind::EdgeLabel(edge.id));
        let route = &native.route;
        let endpoints = route.first().zip(route.last()).and_then(|(&start, &end)| {
            let &next = route.iter().find(|&&point| distance(start, point) > 1e-5)?;
            let &previous = route
                .iter()
                .rev()
                .find(|&&point| distance(end, point) > 1e-5)?;
            Some((
                terminal(edge.from, start, next, graph, placed, &obstacles)?,
                terminal(edge.to, end, previous, graph, placed, &obstacles)?,
            ))
        });
        let candidate = endpoints
            .filter(|_| edge.from != edge.to)
            .and_then(|(start, end)| {
                Grid::new(placed.size, &obstacles, start, end)?.route(start, end, &used)
            });
        let revised = candidate
            .filter(|route| {
                let length = |path: &[Point]| {
                    path.windows(2)
                        .map(|pair| distance(pair[0], pair[1]))
                        .sum::<f64>()
                };
                let original = simplify(native.route.iter().copied());
                route != &original
                    && length(route) <= length(&original) + 1e-5
                    && route.len() <= original.len()
            })
            .and_then(|route| {
                let label = if let Some(text) = &edge.label {
                    Some(place_label(
                        &route, text.size, placed, edge.id, &obstacles, &borders,
                    )?)
                } else {
                    None
                };
                Some((route, label))
            });
        let actual = placed.edges.get_mut(&edge.id).expect("edge was present");
        if let Some((route, label)) = revised {
            actual.route = route;
            actual.label = label;
        }
        if let (Some(origin), Some(text)) = (actual.label, &edge.label) {
            let rect = Rect {
                origin,
                size: text.size,
            };
            obstacles.push(Obstacle {
                bounds: padded(rect, CLEARANCE),
                kind: ObstacleKind::Solid,
            });
            // A label wider than the lane on either side of a direct shaft can
            // use the adjacent margin without moving any of the laid-out nodes.
            if right(rect) + CLEARANCE > placed.size.width {
                placed.size.width = right(rect) + CLEARANCE;
            }
            if bottom(rect) + CLEARANCE > placed.size.height {
                placed.size.height = bottom(rect) + CLEARANCE;
            }
        }
        used.extend(actual.route.windows(2).map(|pair| (pair[0], pair[1])));
    }
}

struct Grid<'a> {
    xs: Vec<f64>,
    ys: Vec<f64>,
    obstacles: &'a [Obstacle],
}

impl<'a> Grid<'a> {
    fn new(size: Size, obstacles: &'a [Obstacle], start: Terminal, end: Terminal) -> Option<Self> {
        let mut xs = vec![1.0, size.width - 1.0, start.stub.x, end.stub.x];
        let mut ys = vec![1.0, size.height - 1.0, start.stub.y, end.stub.y];
        for item in obstacles {
            let bounds = item.bounds;
            xs.extend([bounds.origin.x, right(bounds)]);
            ys.extend([bounds.origin.y, bottom(bounds)]);
        }
        for (values, max) in [(&mut xs, size.width), (&mut ys, size.height)] {
            values.retain(|&coord| (0.0..=max).contains(&coord));
            values.sort_by(f64::total_cmp);
            values.dedup();
        }
        (xs.len().saturating_mul(ys.len()) <= MAX_GRID_POINTS).then_some(Self { xs, ys, obstacles })
    }

    fn cell(&self, point: Point) -> Option<usize> {
        let x = self
            .xs
            .binary_search_by(|coord| coord.total_cmp(&point.x))
            .ok()?;
        let y = self
            .ys
            .binary_search_by(|coord| coord.total_cmp(&point.y))
            .ok()?;
        Some(y * self.xs.len() + x)
    }

    fn point(&self, cell: usize) -> Point {
        Point {
            x: self.xs[cell % self.xs.len()],
            y: self.ys[cell / self.xs.len()],
        }
    }

    fn neighbors(&self, cell: usize) -> impl Iterator<Item = (usize, Axis)> {
        let width = self.xs.len();
        let x = cell % width;
        let y = cell / width;
        [
            (x > 0).then(|| (cell - 1, Axis::Horizontal)),
            (x + 1 < width).then(|| (cell + 1, Axis::Horizontal)),
            (y > 0).then(|| (cell - width, Axis::Vertical)),
            (y + 1 < self.ys.len()).then(|| (cell + width, Axis::Vertical)),
        ]
        .into_iter()
        .flatten()
    }

    fn route(&self, start: Terminal, end: Terminal, used: &[(Point, Point)]) -> Option<Vec<Point>> {
        let first = self.cell(start.stub)? * 2 + axis_index(start.axis);
        let last = self.cell(end.stub)?;
        let mut costs = vec![f64::INFINITY; self.xs.len() * self.ys.len() * 2];
        let mut previous = vec![usize::MAX; costs.len()];
        let mut queue = BinaryHeap::new();
        costs[first] = 0.0;
        queue.push(State {
            at: first,
            cost: 0.0,
            estimate: distance(start.stub, end.stub),
        });
        let mut goal = None;
        let mut best = f64::INFINITY;
        while let Some(State { at, estimate, cost }) = queue.pop() {
            if estimate >= best {
                break;
            }
            if cost > costs[at] {
                continue;
            }
            let cell = at / 2;
            if cell == last {
                let score = cost
                    + if at % 2 == axis_index(end.axis) {
                        0.0
                    } else {
                        TURN_COST
                    };
                if score < best {
                    best = score;
                    goal = Some(at);
                }
                continue;
            }
            let here = self.point(cell);
            for (next_cell, direction) in self.neighbors(cell) {
                let next = self.point(next_cell);
                let reverses_start = at == first
                    && direction == start.axis
                    && distance(next, start.anchor) < distance(here, start.anchor);
                let reverses_end = next_cell == last
                    && direction == end.axis
                    && distance(here, end.anchor) < distance(next, end.anchor);
                if reverses_start
                    || reverses_end
                    || previous[at] / 2 == next_cell
                    || !clear(here, next, self.obstacles)
                {
                    continue;
                }
                let index = axis_index(direction);
                let next_cost = cost
                    + distance(here, next)
                    + if index == at % 2 { 0.0 } else { TURN_COST }
                    + congestion(here, next, used);
                let next_state = next_cell * 2 + index;
                if next_cost < costs[next_state] {
                    costs[next_state] = next_cost;
                    previous[next_state] = at;
                    queue.push(State {
                        at: next_state,
                        cost: next_cost,
                        estimate: next_cost + distance(next, end.stub),
                    });
                }
            }
        }
        let mut path = vec![end.anchor];
        let mut at = goal?;
        while at != first {
            path.push(self.point(at / 2));
            at = previous[at];
        }
        path.extend([start.stub, start.anchor]);
        Some(simplify(path.into_iter().rev()))
    }
}

fn axis_index(direction: Axis) -> usize {
    match direction {
        Axis::Horizontal => 0,
        Axis::Vertical => 1,
    }
}

#[derive(Clone, Copy)]
struct State {
    at: usize,
    cost: f64,
    estimate: f64,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for State {}
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimate
            .total_cmp(&self.estimate)
            .then_with(|| self.at.cmp(&other.at))
    }
}

fn congestion(a: Point, b: Point, used: &[(Point, Point)]) -> f64 {
    let (a, b, horizontal) = if axis(a, b) == Axis::Horizontal {
        (a, b, true)
    } else {
        (Point { x: a.y, y: a.x }, Point { x: b.y, y: b.x }, false)
    };
    let (min, max) = (a.x.min(b.x), a.x.max(b.x));
    used.iter()
        .map(|&(mut c, mut d)| {
            if !horizontal {
                std::mem::swap(&mut c.x, &mut c.y);
                std::mem::swap(&mut d.x, &mut d.y);
            }
            if close(c.y, d.y) {
                if close(a.y, c.y) {
                    3.0 * (max.min(c.x.max(d.x)) - min.max(c.x.min(d.x))).max(0.0)
                } else {
                    0.0
                }
            } else if c.x > min && c.x <= max && a.y > c.y.min(d.y) && a.y < c.y.max(d.y) {
                12.0
            } else {
                0.0
            }
        })
        .sum()
}

fn simplify(points: impl Iterator<Item = Point>) -> Vec<Point> {
    let mut path: Vec<Point> = Vec::new();
    for point in points {
        match path.as_slice() {
            [.., previous] if distance(*previous, point) < 1e-5 => continue,
            [.., a, b]
                if axis(*a, *b) == axis(*b, point)
                    && close(distance(*a, *b) + distance(*b, point), distance(*a, point)) =>
            {
                *path.last_mut().expect("point is present") = point;
            }
            _ => path.push(point),
        }
    }
    path
}

fn crosses_border(label: Rect, bounds: Rect) -> bool {
    let top_left = bounds.origin;
    let top_right = Point {
        x: right(bounds),
        y: top_left.y,
    };
    let bottom_left = Point {
        x: top_left.x,
        y: bottom(bounds),
    };
    let bottom_right = Point {
        x: top_right.x,
        y: bottom_left.y,
    };
    [
        (top_left, top_right),
        (top_right, bottom_right),
        (bottom_right, bottom_left),
        (bottom_left, top_left),
    ]
    .iter()
    .any(|&(a, b)| hits(a, b, label))
}

fn place_label(
    route: &[Point],
    size: Size,
    placed: &PlacedGraph,
    id: Id,
    obstacles: &[Obstacle],
    borders: &[Rect],
) -> Option<Point> {
    const GAP: f64 = 5.0;
    let mut segments: Vec<_> = route.windows(2).collect();
    segments.sort_by(|a, b| distance(b[0], b[1]).total_cmp(&distance(a[0], a[1])));
    let mut expanded: Option<(f64, Point)> = None;
    for pair in segments {
        let [a, b] = [pair[0], pair[1]];
        for fraction in [0.5, 0.25, 0.75] {
            let at = Point {
                x: a.x + fraction * (b.x - a.x),
                y: a.y + fraction * (b.y - a.y),
            };
            let offsets = match axis(a, b) {
                Axis::Horizontal => [
                    Point {
                        x: -size.width / 2.0,
                        y: -size.height - GAP,
                    },
                    Point {
                        x: -size.width / 2.0,
                        y: GAP,
                    },
                ],
                Axis::Vertical => [
                    Point {
                        x: -size.width - GAP,
                        y: -size.height / 2.0,
                    },
                    Point {
                        x: GAP,
                        y: -size.height / 2.0,
                    },
                ],
            };
            for offset in offsets {
                let origin = at.offset(offset);
                let area = padded(Rect { origin, size }, CLEARANCE);
                if area.origin.x >= 0.0
                    && area.origin.y >= 0.0
                    && obstacles
                        .iter()
                        .all(|obstacle| !overlaps(area, obstacle.bounds))
                    && borders.iter().all(|&border| !crosses_border(area, border))
                    && route.windows(2).all(|pair| !hits(pair[0], pair[1], area))
                    && placed
                        .edges
                        .iter()
                        .filter(|(&edge, _)| edge != id)
                        .all(|(_, edge)| {
                            edge.route
                                .windows(2)
                                .all(|pair| !hits(pair[0], pair[1], area))
                        })
                {
                    let growth = (right(area) - placed.size.width).max(0.0)
                        + (bottom(area) - placed.size.height).max(0.0);
                    if growth == 0.0 {
                        return Some(origin);
                    }
                    if expanded.is_none_or(|(best, _)| growth < best) {
                        expanded = Some((growth, origin));
                    }
                }
            }
        }
    }
    expanded.map(|(_, origin)| origin)
}
