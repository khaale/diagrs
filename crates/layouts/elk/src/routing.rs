//! Obstacle-aware route refinement after ELK has fixed nodes and explicit ports.

use std::{
    cmp::Ordering,
    collections::{BTreeSet, BinaryHeap},
};

use diagrs_graphics::{OccurrenceId as Id, Point, Rect, Size};
use diagrs_structural::{
    presentation::{
        MeasuredEdge, MeasuredGraph, MeasuredPort, PlacedEdge, PlacedGraph, Side, LABEL_INSET,
        MAX_SOCKET_RADIUS,
    },
    Direction,
};

use super::{close, Axis, EPSILON};

mod lanes;
pub(super) mod notes;

const CLEARANCE: f64 = 3.0;
const TERMINAL_GAP: f64 = 8.0;
const EDGE_LABEL_GAP: f64 = 5.0;
// A connector needs room for its terminal stub between the heading and
// the first card, including clearance on both sides.
pub(super) const HEADING_ROUTE_INSET: f64 = TERMINAL_GAP + 2.0 * CLEARANCE;
const MAX_NATIVE_REPAIRS: usize = 32;
const ROUTE_MARGIN: f64 = 1.0;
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
    GlyphLabel(Id),
    Heading,
    Note(usize),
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

fn touches(a: Point, b: Point, c: Point, d: Point) -> bool {
    // All four points are on orthogonal segments. Include their endpoints to
    // rule out accidental T-junctions and shared implicit attachment points.
    let meets =
        |a: f64, b: f64, c: f64, d: f64| a.min(b) <= c.max(d) + 1e-5 && c.min(d) <= a.max(b) + 1e-5;
    meets(a.x, b.x, c.x, d.x) && meets(a.y, b.y, c.y, d.y)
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
        if containers.contains(&node.id) || node.glyph_size().is_some() {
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
                        kind: if node.glyph_size().is_some() {
                            ObstacleKind::GlyphLabel(node.id)
                        } else if graph.unshifted_headings.contains(&node.id) {
                            ObstacleKind::Heading
                        } else {
                            ObstacleKind::Solid
                        },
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
    result.extend(placed.notes.iter().map(|(&id, note)| Obstacle {
        bounds: padded(note.bounds, CLEARANCE),
        kind: ObstacleKind::Note(id),
    }));
    result
}

fn terminal(
    id: Id,
    anchor: Point,
    adjacent: Point,
    ports: &[MeasuredPort],
    placed: &PlacedGraph,
    obstacles: &[Obstacle],
) -> Option<Terminal> {
    let port = ports.iter().find(|port| port.id == id);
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

/// For a blocked implicit compound-face terminal, check the nearest clear
/// position on the same face. A connection to a descendant can point into its
/// source frame, so the authored heading may block the original terminal stub.
fn repair_terminal(
    id: Id,
    anchor: Point,
    adjacent: Point,
    graph: &MeasuredGraph,
    placed: &PlacedGraph,
    obstacles: &[Obstacle],
    repairing: bool,
) -> Option<Terminal> {
    let original = terminal(id, anchor, adjacent, &graph.ports, placed, obstacles);
    if original.is_some() || !repairing || !graph.nodes.iter().any(|node| node.parent == Some(id)) {
        return original;
    }
    let face = placed.nodes.get(&id)?.bounds;
    let along = axis(anchor, adjacent);
    let far = Point {
        x: right(face),
        y: bottom(face),
    };
    let on_face = close(along.along(anchor), along.along(face.origin))
        || close(along.along(anchor), along.along(far));
    if !on_face {
        return None;
    }
    let low = along.across(face.origin) + TERMINAL_GAP;
    let high = along.across(far) - TERMINAL_GAP;
    let channel = along.across(anchor);
    let mut slots: Vec<_> = obstacles
        .iter()
        .flat_map(|item| {
            [
                along.across(item.bounds.origin) - 1.0,
                along.across(Point {
                    x: right(item.bounds),
                    y: bottom(item.bounds),
                }) + 1.0,
            ]
        })
        .filter(|&p| low <= p && p <= high)
        .collect();
    slots.sort_by(|a, b| (a - channel).abs().total_cmp(&(b - channel).abs()));
    for slot in slots {
        let moved = along.at(along.along(anchor), slot);
        let next = along.at(along.along(adjacent), slot);
        if let Some(clear) = terminal(id, moved, next, &graph.ports, placed, obstacles) {
            return Some(clear);
        }
    }
    None
}

// A downward glyph tip may have no clear routing stub before its caption.
// On an implicit actor endpoint the shaft can instead meet a visible side.
fn actor_side_terminal(
    id: Id,
    original: Point,
    graph: &MeasuredGraph,
    placed: &PlacedGraph,
    obstacles: &[Obstacle],
) -> Option<Terminal> {
    let node = graph
        .nodes
        .iter()
        .find(|node| node.id == id && node.caption_anchor)?;
    let bounds = placed.nodes.get(&id)?.bounds;
    let mut anchors = [Direction::Left, Direction::Right].map(|side| {
        let anchor = node.actor_glyph_anchor(bounds, side).expect("actor side");
        let dx = if side == Direction::Left { -1.0 } else { 1.0 };
        (anchor, anchor.offset(Point { x: dx, y: 0.0 }))
    });
    anchors.sort_by(|(a, _), (b, _)| distance(original, *a).total_cmp(&distance(original, *b)));
    anchors
        .into_iter()
        .find_map(|(anchor, next)| terminal(id, anchor, next, &graph.ports, placed, obstacles))
}

impl Axis {
    fn along(self, point: Point) -> f64 {
        match self {
            Self::Horizontal => point.x,
            Self::Vertical => point.y,
        }
    }

    fn across(self, point: Point) -> f64 {
        match self {
            Self::Horizontal => point.y,
            Self::Vertical => point.x,
        }
    }

    fn at(self, along: f64, across: f64) -> Point {
        match self {
            Self::Horizontal => Point {
                x: along,
                y: across,
            },
            Self::Vertical => Point {
                x: across,
                y: along,
            },
        }
    }
}

fn side_span(axis: Axis, card: Rect) -> (f64, f64) {
    let far = Point {
        x: right(card),
        y: bottom(card),
    };
    (
        axis.across(card.origin) + 2.0 * CLEARANCE,
        axis.across(far) - 2.0 * CLEARANCE,
    )
}

fn opposing_faces(cards: [Rect; 2], terminals: [Terminal; 2]) -> bool {
    let [from, to] = cards;
    let [start, end] = terminals;
    let axis = start.axis;
    let a = axis.along(start.anchor);
    let b = axis.along(end.anchor);
    let forward = b > a;
    let boundary = |card: Rect, far| {
        let corner = if far {
            Point {
                x: right(card),
                y: bottom(card),
            }
        } else {
            card.origin
        };
        axis.along(corner)
    };
    axis == end.axis
        && !close(a, b)
        && (axis.along(start.stub) > a) == forward
        && (axis.along(end.stub) < b) == forward
        && close(a, boundary(from, forward))
        && close(b, boundary(to, !forward))
}

/// Try common lanes on the native sides, in order of distance from their anchors.
fn aligned_routes(
    cards: [Rect; 2],
    terminals: [Terminal; 2],
    obstacles: &[Obstacle],
    foreign_segments: &[(Point, Point)],
    label: Option<Size>,
    viewport: Size,
) -> Vec<[Point; 2]> {
    let [from, to] = cards;
    let [start, end] = terminals;
    let axis = start.axis;
    let a = axis.along(start.anchor);
    let b = axis.along(end.anchor);
    let separation = 2.0 * CLEARANCE;
    let (from_low, from_high) = side_span(axis, from);
    let (to_low, to_high) = side_span(axis, to);
    let low = from_low.max(to_low);
    let high = from_high.min(to_high);
    if low > high {
        return Vec::new();
    }
    let preferred = ((axis.across(start.anchor) + axis.across(end.anchor)) / 2.0).clamp(low, high);
    let mut lanes = vec![low, high, preferred];
    let occupies_span = |p, q| {
        let c = axis.along(p);
        let d = axis.along(q);
        c.min(d) < a.max(b) && c.max(d) > a.min(b)
    };
    for obstacle in obstacles {
        let bounds = obstacle.bounds;
        let far = Point {
            x: right(bounds),
            y: bottom(bounds),
        };
        if occupies_span(bounds.origin, far) {
            lanes.extend([axis.across(bounds.origin), axis.across(far)]);
        }
    }
    let nearby_parallel: Vec<_> = foreign_segments
        .iter()
        .filter_map(|&(p, q)| {
            let at = axis.across(p);
            (close(at, axis.across(q)) && occupies_span(p, q)).then_some(at)
        })
        .collect();
    for &at in &nearby_parallel {
        lanes.extend([at - separation, at + separation]);
    }
    // A lane near the edge of the viewport can move just enough to fit a label.
    if let Some(size) = label {
        let across_size = |size: Size| {
            axis.across(Point {
                x: size.width,
                y: size.height,
            })
        };
        let room = across_size(size) + EDGE_LABEL_GAP + LABEL_INSET;
        lanes.extend([room, across_size(viewport) - room]);
    }
    lanes.retain(|&lane| {
        (low..=high).contains(&lane)
            && nearby_parallel
                .iter()
                .all(|at| (at - lane).abs() >= separation - 1e-5)
    });
    lanes.sort_by(f64::total_cmp);
    lanes.dedup();
    lanes.sort_by(|x, y| (x - preferred).abs().total_cmp(&(y - preferred).abs()));
    lanes
        .into_iter()
        .map(|lane| [axis.at(a, lane), axis.at(b, lane)])
        .collect()
}

/// Keep one existing crossbar and try extending its legs to the same card faces.
fn elbow_shortcuts(route: &[Point], cards: [Rect; 2], axis: Axis) -> Vec<[Point; 4]> {
    if route.len() <= 4 {
        return Vec::new();
    }
    let from = axis.along(route[0]);
    let to = axis.along(route[route.len() - 1]);
    let between = from.min(to) + TERMINAL_GAP..=from.max(to) - TERMINAL_GAP;
    let (from_lo, from_hi) = side_span(axis, cards[0]);
    let (to_lo, to_hi) = side_span(axis, cards[1]);
    let mut candidates: Vec<_> = route
        .windows(2)
        .filter_map(|pair| {
            let [a, b] = [pair[0], pair[1]];
            let (x, y) = (axis.across(a), axis.across(b));
            (close(axis.along(a), axis.along(b))
                && between.contains(&axis.along(a))
                && (from_lo..=from_hi).contains(&x)
                && (to_lo..=to_hi).contains(&y))
            .then(|| [axis.at(from, x), a, b, axis.at(to, y)])
        })
        .collect();
    candidates.sort_by(|a, b| path_length(a).total_cmp(&path_length(b)));
    candidates
}

fn path_length(route: &[Point]) -> f64 {
    route
        .windows(2)
        .map(|pair| distance(pair[0], pair[1]))
        .sum()
}

#[derive(Clone, Copy, Default)]
pub(super) struct RouteQuality {
    pub(super) crossings: usize,
    pub(super) contacts: bool,
    pub(super) bends: usize,
    pub(super) length: f64,
}

impl RouteQuality {
    pub(super) fn better_than(self, other: Self) -> bool {
        (self.crossings, self.bends, self.length) < (other.crossings, other.bends, other.length)
    }
}

#[derive(Default)]
struct LaneInteraction {
    crossings: usize,
    contacts: usize,
    close_length: f64,
}

fn lane_interaction(route: &[Point], neighbor: &[(Point, Point)]) -> LaneInteraction {
    let mut result = LaneInteraction::default();
    for pair in route.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let along = axis(a, b);
        for &(c, d) in neighbor {
            if along == axis(c, d) {
                let gap = (along.across(a) - along.across(c)).abs();
                if gap < 6.0 - EPSILON {
                    let (a, b, c, d) = (
                        along.along(a),
                        along.along(b),
                        along.along(c),
                        along.along(d),
                    );
                    result.close_length +=
                        (a.max(b).min(c.max(d)) - a.min(b).max(c.min(d))).max(0.0);
                }
            }
            if touches(a, b, c, d) {
                if along != axis(c, d)
                    && inside_segment(along.along(c), along.along(a), along.along(b))
                    && inside_segment(along.across(a), along.across(c), along.across(d))
                {
                    result.crossings += 1;
                } else {
                    result.contacts += 1;
                }
            }
        }
    }
    result
}

fn inside_segment(value: f64, start: f64, end: f64) -> bool {
    start.min(end) + EPSILON < value && value < start.max(end) - EPSILON
}

fn preserves_lanes(route: &[Point], original: &[Point], neighbors: &[Vec<(Point, Point)>]) -> bool {
    neighbors.iter().all(|neighbor| {
        let prior = lane_interaction(original, neighbor);
        let next = lane_interaction(route, neighbor);
        next.crossings <= prior.crossings
            && next.contacts <= prior.contacts
            && next.close_length <= prior.close_length + EPSILON
    })
}

pub(super) fn quality(placed: &PlacedGraph) -> RouteQuality {
    let mut quality = RouteQuality::default();
    let mut previous = Vec::new();
    let mut routes: Vec<_> = placed.edges.iter().collect();
    routes.sort_by_key(|(id, _)| **id);
    for (_, edge) in routes {
        let route = simplify(edge.route.iter().copied());
        quality.bends += route.len().saturating_sub(2);
        quality.length += path_length(&route);
        for pair in route.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let along = axis(a, b);
            for &(c, d) in &previous {
                if !touches(a, b, c, d) {
                    continue;
                }
                let inside = |v: f64, start: f64, end: f64| {
                    start.min(end) + 1e-5 < v && v < start.max(end) - 1e-5
                };
                if along != axis(c, d)
                    && inside(along.along(c), along.along(a), along.along(b))
                    && inside(along.across(a), along.across(c), along.across(d))
                {
                    quality.crossings += 1;
                } else {
                    quality.contacts = true;
                }
            }
        }
        previous.extend(route.windows(2).map(|p| (p[0], p[1])));
    }
    quality
}

/// Check the same endpoint label detours that the structural presenter
/// paints. Candidate scoring includes these extra bends and shaft lengths.
pub(super) fn detour_endpoint_labels(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    separate_stems: bool,
) {
    for node in graph
        .nodes
        .iter()
        .filter(|node| node.glyph_size().is_some())
    {
        let geometry = &placed.nodes[&node.id];
        let mut sides = [Vec::new(), Vec::new()];
        for edge in graph
            .edges
            .iter()
            .filter(|edge| edge.from == node.id || edge.to == node.id)
        {
            let from = edge.from == node.id;
            let Some(shaft) = placed.edges.get(&edge.id) else {
                continue;
            };
            let route = &shaft.route;
            let points = |index: usize| route[if from { index } else { route.len() - 1 - index }];
            let Some(stub) = (1..route.len())
                .map(points)
                .find(|point| *point != points(0))
            else {
                continue;
            };
            let tip = points(0);
            let Some(detour) = node.endpoint_label_detour(geometry, [tip, stub].into_iter()) else {
                continue;
            };
            let side = usize::from(detour[1].x > detour[0].x);
            let distance = (detour[1].x - detour[0].x).abs();
            sides[side].push((distance, edge.id, from, tip, stub, detour));
        }
        for (index, stems) in sides.iter_mut().enumerate() {
            let outward = if index == 0 { -1.0 } else { 1.0 };
            stems.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let mut preceding_y = f64::INFINITY;
            for (lane, (_, id, from, tip, stub, mut detour)) in stems.iter().copied().enumerate() {
                let spacing = lane as f64 * 6.0;
                let before = detour[0].y.min(preceding_y - 1.0).max(tip.y + 0.5);
                let after = detour[2].y + spacing;
                if separate_stems && (after < stub.y - EPSILON || lane == 0) {
                    detour[0].y = before;
                    detour[1].y = before;
                    detour[1].x += outward * spacing;
                    detour[2].x += outward * spacing;
                    detour[2].y = after;
                    detour[3].y = after;
                }
                preceding_y = detour[0].y;
                let route = &mut placed.edges.get_mut(&id).expect("edge was placed").route;
                route.dedup();
                if from {
                    route.splice(1..1, detour);
                } else {
                    let end = route.len() - 1;
                    route.splice(end..end, detour.into_iter().rev());
                }
            }
        }
    }
}

fn native_shaft_clear(
    edge: &MeasuredEdge,
    route: &[Point],
    shapes: &[Obstacle],
    interfaces: &BTreeSet<Id>,
) -> bool {
    let last = route.len().saturating_sub(2);
    route.windows(2).enumerate().all(|(index, pair)| {
        let [a, b] = [pair[0], pair[1]];
        (close(a.x, b.x) || close(a.y, b.y))
            && shapes.iter().all(|item| {
                let tolerance = match item.kind {
                    ObstacleKind::Shape(id) if id == edge.from || id == edge.to => {
                        // A circle contact sits inside the layout envelope. The
                        // terminal leg can pass through that part of its envelope.
                        if interfaces.contains(&id)
                            && ((id == edge.from && index == 0) || (id == edge.to && index == last))
                        {
                            return true;
                        }
                        CLEARANCE
                    }
                    ObstacleKind::GlyphLabel(id) if id == edge.from || id == edge.to => CLEARANCE,
                    _ => 0.0,
                };
                !hits(a, b, padded(item.bounds, -tolerance - EPSILON))
            })
    })
}

/// Route visible unranked edges around the finalized placement. The ranking
/// pass never sees them, and clearance can move only their own shafts.
pub(super) fn route_unranked(
    graph: &MeasuredGraph,
    ranked: &[MeasuredEdge],
    placed: &mut PlacedGraph,
) {
    let center = |bounds: Rect| {
        bounds.origin.offset(Point {
            x: bounds.size.width / 2.0,
            y: bounds.size.height / 2.0,
        })
    };
    let bounds = |id| {
        placed.nodes.get(&id).map(|node| node.bounds).or_else(|| {
            placed.ports.get(&id).map(|port| Rect {
                origin: port.anchor,
                size: Size::default(),
            })
        })
    };
    for edge in &graph.edges {
        let (Some(a), Some(b)) = (bounds(edge.from), bounds(edge.to)) else {
            continue;
        };
        let [mut start, mut end] = [center(a), center(b)];
        let route = if let Some(rows) = graph.row_anchors.get(&edge.id) {
            let horizontal = a.origin.x >= right(b) || b.origin.x >= right(a);
            let facing_right = start.x < end.x;
            start.x = if !horizontal || facing_right { right(a) } else { a.origin.x };
            end.x = if !horizontal || !facing_right { right(b) } else { b.origin.x };
            if let Some(row) = rows[0] {
                start.y = a.origin.y + row.offset_y;
            }
            if let Some(row) = rows[1] {
                end.y = b.origin.y + row.offset_y;
            }
            let x = if horizontal {
                f64::midpoint(start.x, end.x)
            } else {
                start.x.max(end.x) + TERMINAL_GAP
            };
            vec![start, Point { x, y: start.y }, Point { x, y: end.y }, end]
        } else if edge.from == edge.to {
            start.x = right(a);
            end.y = bottom(a);
            vec![
                start,
                Point {
                    x: start.x + HEADING_ROUTE_INSET,
                    y: start.y,
                },
                Point {
                    x: start.x + HEADING_ROUTE_INSET,
                    y: end.y + HEADING_ROUTE_INSET,
                },
                Point {
                    x: end.x,
                    y: end.y + HEADING_ROUTE_INSET,
                },
                end,
            ]
        } else if a.origin.x >= right(b) || b.origin.x >= right(a) {
            let dir = if start.x < end.x { 1.0 } else { -1.0 };
            start.x += dir * a.size.width / 2.0;
            end.x -= dir * b.size.width / 2.0;
            let x = f64::midpoint(start.x, end.x);
            vec![start, Point { x, y: start.y }, Point { x, y: end.y }, end]
        } else {
            let dir = if start.y < end.y { 1.0 } else { -1.0 };
            start.y += dir * a.size.height / 2.0;
            end.y -= dir * b.size.height / 2.0;
            let y = f64::midpoint(start.y, end.y);
            vec![start, Point { x: start.x, y }, Point { x: end.x, y }, end]
        };
        placed.edges.insert(
            edge.id,
            PlacedEdge {
                route: simplify(route.into_iter()),
                label: None,
            },
        );
    }
    let mut shapes = obstacles(graph, placed);
    shapes.extend(
        ranked
            .iter()
            .filter_map(|edge| label_obstacle(edge, placed)),
    );
    let borders: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    let borders: Vec<_> = borders
        .into_iter()
        .map(|id| placed.nodes[&id].bounds)
        .collect();
    let preserved = ranked
        .iter()
        .map(|edge| edge.id)
        .filter(|id| placed.edges.contains_key(id))
        .collect();
    refine_fixed(
        graph,
        placed,
        shapes.clone(),
        &borders,
        Some(&preserved),
        true,
        false,
    );
    for edge in &graph.edges {
        let Some(mut layout) = placed.edges.remove(&edge.id) else {
            continue;
        };
        if let Some(label) = &edge.label {
            let origin = place_label(
                &layout.route,
                label.size,
                placed,
                edge.id,
                &shapes,
                &borders,
                None,
            )
            .unwrap_or_else(|| Point {
                x: placed.size.width + CLEARANCE,
                y: layout.route.first().map_or(CLEARANCE, |p| p.y),
            });
            layout.label = Some(origin);
            shapes.push(Obstacle {
                bounds: padded(
                    Rect {
                        origin,
                        size: label.size,
                    },
                    CLEARANCE,
                ),
                kind: ObstacleKind::EdgeLabel(edge.id),
            });
        }
        placed.size = layout
            .route
            .iter()
            .copied()
            .chain(
                layout
                    .label
                    .zip(edge.label.as_ref())
                    .map(|(origin, label)| {
                        origin.offset(Point {
                            x: label.size.width,
                            y: label.size.height,
                        })
                    }),
            )
            .fold(placed.size, |size, point| Size {
                width: size.width.max(point.x + ROUTE_MARGIN),
                height: size.height.max(point.y + ROUTE_MARGIN),
            });
        placed.edges.insert(edge.id, layout);
    }
}

/// Keep clear native shafts fixed and repair only the ones that intrude on
/// a card or heading. Existing edge labels can be repositioned afterwards.
pub(super) fn repair_native_shaft_clearance(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
) -> bool {
    repair_shaft_clearance(graph, placed, false, false)
}

pub(super) fn repair_compact_clearance(graph: &MeasuredGraph, placed: &mut PlacedGraph) -> bool {
    repair_shaft_clearance(graph, placed, true, false)
}

pub(super) fn repair_plantuml_shaft_clearance(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
) -> bool {
    repair_shaft_clearance(graph, placed, false, true)
}

fn repair_shaft_clearance(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    preserve_lanes: bool,
    free_actor_sides: bool,
) -> bool {
    let shapes = obstacles(graph, placed);
    let interfaces = graph
        .nodes
        .iter()
        .filter(|n| n.interface_diameter.is_some())
        .map(|n| n.id)
        .collect();
    let visible = || graph.edges.iter().filter(|edge| !edge.hidden);
    let preserved: BTreeSet<_> = visible()
        .filter(|edge| {
            native_shaft_clear(edge, &placed.edges[&edge.id].route, &shapes, &interfaces)
        })
        .map(|edge| edge.id)
        .collect();
    let repairs = visible().count() - preserved.len();
    if repairs == 0 {
        return true;
    }
    if repairs > MAX_NATIVE_REPAIRS {
        return false;
    }

    let repaired = |placed: &PlacedGraph| {
        visible().all(|edge| {
            preserved.contains(&edge.id)
                || native_shaft_clear(edge, &placed.edges[&edge.id].route, &shapes, &interfaces)
        })
    };
    let clear_labels: Vec<_> = graph
        .edges
        .iter()
        .filter_map(|edge| label_obstacle(edge, placed))
        .filter(|label| !shaft_hits(placed, padded(label.bounds, -CLEARANCE + EPSILON)))
        .map(|label| Obstacle {
            kind: ObstacleKind::Solid,
            ..label
        })
        .collect();
    if !clear_labels.is_empty() {
        let mut candidate = placed.clone();
        let occupied = shapes.iter().copied().chain(clear_labels).collect();
        refine_fixed(
            graph,
            &mut candidate,
            occupied,
            &[],
            Some(&preserved),
            preserve_lanes,
            free_actor_sides,
        );
        if repaired(&candidate) {
            *placed = candidate;
            return true;
        }
    }
    refine_fixed(
        graph,
        placed,
        shapes.clone(),
        &[],
        Some(&preserved),
        preserve_lanes,
        free_actor_sides,
    );
    repaired(placed)
}

/// Keep a simpler section when the native route was blocked by one heading.
/// Reserve the measured title plus two pixels for its stroke and keep every
/// other obstacle, neighboring connection and endpoint fixed.
pub(super) fn restore_heading_routes(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    native: &PlacedGraph,
) {
    let mut shapes = obstacles(graph, placed);
    if !shapes.iter().any(|item| item.kind == ObstacleKind::Heading) {
        return;
    }
    let interfaces = graph
        .nodes
        .iter()
        .filter(|node| node.interface_diameter.is_some())
        .map(|node| node.id)
        .collect();
    let containers: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    let borders: Vec<_> = containers
        .iter()
        .map(|id| placed.nodes[id].bounds)
        .collect();
    for edge in &graph.edges {
        shapes.extend(label_obstacle(edge, placed));
        if let Some((positions, labels)) = placed
            .endpoint_labels
            .get(&edge.id)
            .zip(graph.endpoint_labels.get(&edge.id))
        {
            shapes.extend(positions.iter().zip(labels).filter_map(|(origin, label)| {
                Some(Obstacle {
                    bounds: padded(
                        Rect {
                            origin: (*origin)?,
                            size: label.as_ref()?.size,
                        },
                        CLEARANCE,
                    ),
                    kind: ObstacleKind::Solid,
                })
            }));
        }
    }

    for edge in &graph.edges {
        let Some((raw, current)) = native.edges.get(&edge.id).zip(placed.edges.get(&edge.id))
        else {
            continue;
        };
        let raw = simplify(raw.route.iter().copied());
        let current = simplify(current.route.iter().copied());
        if raw.len() + 2 > current.len() || !same_terminals(&raw, &current) {
            continue;
        }
        let own_label = |item: &Obstacle| item.kind == ObstacleKind::EdgeLabel(edge.id);
        let mut blockers = shapes.iter().enumerate().filter(|(_, item)| {
            !own_label(item)
                && !native_shaft_clear(edge, &raw, std::slice::from_ref(item), &interfaces)
        });
        let Some((index, heading)) = blockers.next() else {
            continue;
        };
        if heading.kind != ObstacleKind::Heading || blockers.next().is_some() {
            continue;
        }

        let neighbors = placed
            .edges
            .iter()
            .filter(|(id, _)| **id != edge.id)
            .map(|(_, geometry)| &geometry.route)
            .chain(placed.notes.values().map(|note| &note.leader))
            .map(|route| {
                simplify(route.iter().copied())
                    .windows(2)
                    .map(|pair| (pair[0], pair[1]))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let clearance = graph.edge_shaft_extents.get(&edge.id).copied().unwrap_or(1.5) + 0.5;
        if clearance >= CLEARANCE {
            continue;
        }
        let mut occupied = shapes.clone();
        occupied[index].bounds = padded(heading.bounds, clearance - CLEARANCE);
        occupied.retain(|item| !own_label(item));

        let clear = |route: &[Point]| {
            route.len() + 2 <= current.len()
                && same_terminals(route, &current)
                && native_shaft_clear(edge, route, &occupied, &interfaces)
                && neighbors.iter().all(|neighbor| {
                    let before = lane_interaction(&current, neighbor);
                    let after = lane_interaction(route, neighbor);
                    after.crossings <= before.crossings && after.contacts <= before.contacts
                })
        };
        let route = if clear(&raw) {
            raw
        } else {
            let start = terminal(edge.from, raw[0], raw[1], &graph.ports, placed, &occupied);
            let len = raw.len();
            let end = terminal(
                edge.to,
                raw[len - 1],
                raw[len - 2],
                &graph.ports,
                placed,
                &occupied,
            );
            let Some((start, end)) = start.zip(end) else {
                continue;
            };
            let used: Vec<_> = neighbors.iter().flatten().copied().collect();
            let Some(route) = Grid::new(placed.size, &occupied, start, end, &used, false)
                .and_then(|grid| grid.route(start, end))
                .filter(|route| clear(route))
            else {
                continue;
            };
            route
        };

        let mut label = placed.edges[&edge.id].label;
        if shapes
            .iter()
            .any(|item| own_label(item) && route.windows(2).any(|p| hits(p[0], p[1], item.bounds)))
        {
            let Some(origin) = locate_label(
                &route,
                edge.label
                    .as_ref()
                    .expect("edge label obstacle has measured text")
                    .size,
                placed,
                edge.id,
                LabelLanes {
                    obstacles: &shapes
                        .iter()
                        .copied()
                        .filter(|item| !own_label(item))
                        .collect::<Vec<_>>(),
                    borders: &borders,
                    gaps: &[EDGE_LABEL_GAP, 8.0, 12.0, 20.0],
                },
                Some(placed.size),
                &[0.5, 0.25, 0.75, 0.125, 0.375, 0.625, 0.875],
            ) else {
                continue;
            };
            label = Some(origin);
        }
        placed.edges.insert(edge.id, PlacedEdge { route, label });
        if let Some(updated) = label_obstacle(edge, placed) {
            if let Some(original) = shapes.iter_mut().find(|item| own_label(item)) {
                *original = updated;
            }
        }
    }
}

fn same_terminals(a: &[Point], b: &[Point]) -> bool {
    let heading = |from: Point, to: Point| {
        (
            (to.x - from.x > EPSILON, from.x - to.x > EPSILON),
            (to.y - from.y > EPSILON, from.y - to.y > EPSILON),
        )
    };
    let same_leg = |tip: Point, a: Point, b: Point| {
        // Decoration geometry can depend on the terminal leg up to the
        // socket's maximum radius.
        heading(tip, a) == heading(tip, b)
            && close(
                distance(tip, a).min(MAX_SOCKET_RADIUS),
                distance(tip, b).min(MAX_SOCKET_RADIUS),
            )
    };
    a.len() >= 2
        && b.len() >= 2
        && a.first() == b.first()
        && a.last() == b.last()
        && same_leg(a[0], a[1], b[1])
        && same_leg(a[a.len() - 1], a[a.len() - 2], b[b.len() - 2])
}

pub(super) fn note_leaders_clear(graph: &MeasuredGraph, placed: &PlacedGraph) -> bool {
    let occupied = obstacles(graph, placed);
    let labels: Vec<_> = graph
        .edges
        .iter()
        .filter_map(|edge| label_obstacle(edge, placed))
        .collect();
    graph.notes.iter().all(|note| {
        let Some(geometry) = placed.notes.get(&note.annotation) else {
            return false;
        };
        if occupied.iter().chain(&labels).any(|item| {
            item.kind != ObstacleKind::Note(note.annotation)
                && overlaps(geometry.bounds, padded(item.bounds, -CLEARANCE + EPSILON))
        }) || placed.edges.values().any(|shaft| {
            shaft
                .route
                .windows(2)
                .any(|p| hits(p[0], p[1], geometry.bounds))
        }) {
            return false;
        }
        let route = simplify(geometry.leader.iter().copied());
        if route.len() < 2 {
            return false;
        }
        let Some(&terminal) = route.first() else {
            return false;
        };
        if !route.windows(2).all(|pair| {
            (close(pair[0].x, pair[1].x) || close(pair[0].y, pair[1].y))
                && occupied.iter().chain(&labels).all(|item| {
                    item.kind == ObstacleKind::Shape(note.target)
                        || item.kind == ObstacleKind::Note(note.annotation)
                        || !hits(pair[0], pair[1], padded(item.bounds, -CLEARANCE - EPSILON))
                })
        }) {
            return false;
        }
        let foreign_contact = |other: &[Point], common_terminal: bool| {
            let other = simplify(other.iter().copied());
            route.windows(2).any(|p| {
                other.windows(2).any(|q| {
                    if !touches(p[0], p[1], q[0], q[1]) {
                        return false;
                    }
                    let seg = [(q[0], q[1])];
                    let score = lane_interaction(p, &seg);
                    if score.contacts == 0 {
                        return false;
                    }
                    !common_terminal
                        || score.close_length > EPSILON
                        || !p.contains(&terminal)
                        || !q.contains(&terminal)
                })
            })
        };
        !graph.edges.iter().any(|edge| {
            placed.edges.get(&edge.id).is_some_and(|shaft| {
                let common = (edge.from == note.target && shaft.route.first() == Some(&terminal))
                    || (edge.to == note.target && shaft.route.last() == Some(&terminal));
                foreign_contact(&shaft.route, common)
            })
        }) && placed.notes.iter().all(|(&id, leader)| {
            id == note.annotation
                || !foreign_contact(
                    &leader.leader,
                    leader.leader.first() == Some(&terminal)
                        && graph
                            .notes
                            .iter()
                            .any(|other| other.annotation == id && other.target == note.target),
                )
        })
    })
}

fn shaft_hits(placed: &PlacedGraph, bounds: Rect) -> bool {
    placed
        .edges
        .values()
        .map(|edge| edge.route.as_slice())
        .chain(placed.notes.values().map(|note| note.leader.as_slice()))
        .any(|route| route.windows(2).any(|p| hits(p[0], p[1], bounds)))
}

/// A clearance-first retry can still recover an original lane when its
/// neighbors and label work with the repaired geometry.
pub(super) fn restore_clear_lanes(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    native: &PlacedGraph,
) {
    let shapes = obstacles(graph, placed);
    let interfaces = graph
        .nodes
        .iter()
        .filter(|n| n.interface_diameter.is_some())
        .map(|n| n.id)
        .collect();
    let containers: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    let borders: Vec<_> = containers
        .iter()
        .map(|id| placed.nodes[id].bounds)
        .collect();
    for edge in &graph.edges {
        let current = &placed.edges[&edge.id];
        let before = simplify(current.route.iter().copied());
        let original = simplify(native.edges[&edge.id].route.iter().copied());
        if original == before
            || original.first() != before.first()
            || original.last() != before.last()
            || path_length(&original) > path_length(&before) * 1.2
            || original.len() > before.len() + 4
            || !native_shaft_clear(edge, &original, &shapes, &interfaces)
        {
            continue;
        }
        let mut closer = 0.0;
        let mut clear = true;
        for (&id, other) in &placed.edges {
            if id == edge.id {
                continue;
            }
            let segments: Vec<_> = simplify(other.route.iter().copied())
                .windows(2)
                .map(|pair| (pair[0], pair[1]))
                .collect();
            let old = lane_interaction(&before, &segments);
            let restored = lane_interaction(&original, &segments);
            if restored.crossings > old.crossings
                || restored.contacts > old.contacts
                || restored.close_length > old.close_length + EPSILON
            {
                clear = false;
                break;
            }
            closer += old.close_length - restored.close_length;
        }
        if !clear || closer <= EPSILON {
            continue;
        }
        let occupied: Vec<_> = shapes
            .iter()
            .copied()
            .chain(
                graph
                    .edges
                    .iter()
                    .filter(|other| other.id != edge.id)
                    .filter_map(|other| label_obstacle(other, placed)),
            )
            .collect();
        if original.windows(2).any(|p| {
            occupied
                .iter()
                .any(|o| matches!(o.kind, ObstacleKind::EdgeLabel(_)) && hits(p[0], p[1], o.bounds))
        }) {
            continue;
        }
        let label = if let Some(text) = &edge.label {
            let Some(label) = place_label(
                &original,
                text.size,
                placed,
                edge.id,
                &occupied,
                &borders,
                Some(placed.size),
            ) else {
                continue;
            };
            Some(label)
        } else {
            None
        };
        let ego = placed.edges.get_mut(&edge.id).expect("edge was placed");
        ego.route = original;
        ego.label = label;
    }
}

/// Move measured relation labels that intersect shafts, cards, or other labels.
pub(super) fn repair_label_clearance(graph: &MeasuredGraph, placed: &mut PlacedGraph) -> bool {
    let mut shapes = obstacles(graph, placed);
    let borders: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    let borders: Vec<_> = borders
        .into_iter()
        .map(|id| placed.nodes[&id].bounds)
        .collect();
    let mut moved = Vec::new();
    for edge in &graph.edges {
        let Some(label) = label_obstacle(edge, placed) else {
            continue;
        };
        let ink = padded(label.bounds, -CLEARANCE + EPSILON);
        let needs_move = shapes.iter().any(|item| overlaps(ink, item.bounds))
            || borders.iter().any(|&border| crosses_border(ink, border))
            || shaft_hits(placed, ink);
        if needs_move {
            moved.push(edge);
        } else {
            shapes.push(label);
        }
    }

    // Reserve room for the largest displaced text first. An old label that
    // needs to move cannot obstruct another label's new position.
    moved.sort_by(|a, b| {
        let size = |edge: &MeasuredEdge| edge.label.as_ref().expect("visible edge label").size;
        let (a, b) = (size(a), size(b));
        (b.width * b.height).total_cmp(&(a.width * a.height))
    });
    for edge in moved {
        let lanes = LabelLanes {
            obstacles: &shapes,
            borders: &borders,
            gaps: &[EDGE_LABEL_GAP, 3.5, 8.0, 12.0, 20.0],
        };
        let Some(origin) = locate_label(
            &placed.edges[&edge.id].route,
            edge.label.as_ref().expect("visible edge label").size,
            placed,
            edge.id,
            lanes,
            Some(placed.size),
            &[0.5, 0.25, 0.75, 0.125, 0.375, 0.625, 0.875],
        ) else {
            return false;
        };
        placed
            .edges
            .get_mut(&edge.id)
            .expect("edge was present")
            .label = Some(origin);
        shapes.extend(label_obstacle(edge, placed));
    }
    true
}

pub(super) fn placement_clear(graph: &MeasuredGraph, placed: &PlacedGraph) -> bool {
    let shapes = obstacles(graph, placed);
    let labels: Vec<_> = graph
        .edges
        .iter()
        .filter_map(|edge| label_obstacle(edge, placed))
        .collect();
    let containers: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    for edge in &graph.edges {
        let endpoint_cards = [edge.from, edge.to]
            .into_iter()
            .filter(|id| !containers.contains(id))
            .filter_map(|id| placed.nodes.get(&id))
            .map(|node| node.bounds);
        let Some(geometry) = placed.edges.get(&edge.id) else {
            continue;
        };
        if !geometry.route.windows(2).all(|pair| {
            let [a, b] = [pair[0], pair[1]];
            (close(a.x, b.x) || close(a.y, b.y))
                && endpoint_cards.clone().all(|card| !hits(a, b, card))
                && shapes.iter().chain(&labels).all(|item| {
                    item.kind == ObstacleKind::Shape(edge.from)
                        || item.kind == ObstacleKind::Shape(edge.to)
                        || !hits(a, b, item.bounds)
                })
        }) {
            return false;
        }
        if let Some(label) = label_obstacle(edge, placed) {
            if shapes
                .iter()
                .chain(&labels)
                .any(|item| item.kind != label.kind && overlaps(item.bounds, label.bounds))
                || containers
                    .iter()
                    .any(|id| crosses_border(label.bounds, placed.nodes[id].bounds))
            {
                return false;
            }
        }
    }
    true
}

fn label_obstacle(graph_edge: &MeasuredEdge, placed: &PlacedGraph) -> Option<Obstacle> {
    let origin = placed.edges.get(&graph_edge.id)?.label?;
    let size = graph_edge.label.as_ref()?.size;
    Some(Obstacle {
        bounds: padded(Rect { origin, size }, CLEARANCE),
        kind: ObstacleKind::EdgeLabel(graph_edge.id),
    })
}

pub(super) fn refine(graph: &MeasuredGraph, placed: &mut PlacedGraph) {
    refine_routes(graph, placed, false);
}

pub(super) fn refine_compact(graph: &MeasuredGraph, placed: &mut PlacedGraph) {
    refine_routes(graph, placed, true);
}

fn refine_routes(graph: &MeasuredGraph, placed: &mut PlacedGraph, preserve_lanes: bool) {
    let viewport = placed.size;
    let shapes = obstacles(graph, placed);
    let containers: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();
    let borders: Vec<_> = graph
        .nodes
        .iter()
        .filter(|node| containers.contains(&node.id) && !node.labels.is_empty())
        .map(|node| placed.nodes[&node.id].bounds)
        .collect();
    let mut occupied = shapes.clone();
    occupied.extend(
        graph
            .edges
            .iter()
            .filter_map(|edge| label_obstacle(edge, placed)),
    );
    refine_fixed(
        graph,
        placed,
        occupied,
        &borders,
        None,
        preserve_lanes,
        false,
    );

    // Check shorter lanes against the finalized fixed-anchor routes. Moving
    // anchors during the grid search could perturb another edge's route.
    let mut occupied = shapes;
    occupied.extend(
        graph
            .edges
            .iter()
            .filter_map(|edge| label_obstacle(edge, placed)),
    );
    align_implicit(graph, placed, viewport, &containers, occupied, &borders);
    lanes::spread(graph, placed);

    let labeled = graph
        .edges
        .iter()
        .filter_map(|edge| label_obstacle(edge, placed))
        .fold(viewport, |size, label| Size {
            width: size.width.max(right(label.bounds)),
            height: size.height.max(bottom(label.bounds)),
        });
    // The grid may have routed another edge through margin that a label
    // has since vacated. Retain enough canvas for that shaft as well.
    placed.size =
        placed
            .edges
            .values()
            .flat_map(|edge| &edge.route)
            .fold(labeled, |size, point| Size {
                width: size.width.max(point.x + ROUTE_MARGIN),
                height: size.height.max(point.y + ROUTE_MARGIN),
            });
}

fn align_implicit(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    viewport: Size,
    containers: &BTreeSet<Id>,
    mut obstacles: Vec<Obstacle>,
    borders: &[Rect],
) {
    let movable: BTreeSet<_> = graph
        .nodes
        .iter()
        .filter(|node| !containers.contains(&node.id) && node.glyph_size().is_none())
        .map(|node| node.id)
        .collect();
    for edge in &graph.edges {
        if edge.from == edge.to
            || graph.row_anchors.contains_key(&edge.id)
            || !movable.contains(&edge.from)
            || !movable.contains(&edge.to)
        {
            continue;
        }
        let Some(actual) = placed.edges.get(&edge.id) else {
            continue;
        };
        let route = simplify(actual.route.iter().copied());
        if route.len() <= 2 {
            continue;
        }
        obstacles.retain(|item| item.kind != ObstacleKind::EdgeLabel(edge.id));
        if let Some((route, label)) =
            align_edge(edge, &route, placed, viewport, &obstacles, borders)
        {
            let actual = placed.edges.get_mut(&edge.id).expect("edge was present");
            actual.route = route;
            actual.label = label;
        }
        obstacles.extend(label_obstacle(edge, placed));
    }
}

fn align_edge(
    edge: &MeasuredEdge,
    route: &[Point],
    placed: &PlacedGraph,
    viewport: Size,
    obstacles: &[Obstacle],
    borders: &[Rect],
) -> Option<(Vec<Point>, Option<Point>)> {
    let last = route.len() - 1;
    let start = terminal(edge.from, route[0], route[1], &[], placed, obstacles)?;
    let end = terminal(
        edge.to,
        route[last],
        route[last - 1],
        &[],
        placed,
        obstacles,
    )?;
    let foreign_segments: Vec<_> = placed
        .edges
        .iter()
        .filter(|(&id, _)| id != edge.id)
        .map(|(_, edge)| edge.route.as_slice())
        .chain(placed.notes.values().map(|note| note.leader.as_slice()))
        .flat_map(|route| route.windows(2).map(|p| (p[0], p[1])))
        .collect();
    let cards = [
        placed.nodes[&edge.from].bounds,
        placed.nodes[&edge.to].bounds,
    ];
    if !opposing_faces(cards, [start, end]) {
        return None;
    }
    let clear = |route: &[Point]| {
        route.windows(2).all(|pair| {
            let [a, b] = [pair[0], pair[1]];
            obstacles.iter().all(|item| {
                item.kind == ObstacleKind::Shape(edge.from)
                    || item.kind == ObstacleKind::Shape(edge.to)
                    || !hits(a, b, item.bounds)
            }) && foreign_segments.iter().all(|&(c, d)| !touches(a, b, c, d))
        })
    };
    let with_label = |route: Vec<Point>| {
        let label = if let Some(text) = &edge.label {
            Some(place_label(
                &route,
                text.size,
                placed,
                edge.id,
                obstacles,
                borders,
                Some(viewport),
            )?)
        } else {
            None
        };
        Some((route, label))
    };
    aligned_routes(
        cards,
        [start, end],
        obstacles,
        &foreign_segments,
        edge.label.as_ref().map(|label| label.size),
        viewport,
    )
    .into_iter()
    .filter(|candidate| clear(candidate))
    .find_map(|candidate| with_label(candidate.to_vec()))
    .or_else(|| {
        let length = path_length(route);
        elbow_shortcuts(route, cards, start.axis)
            .into_iter()
            .filter(|candidate| path_length(candidate) <= length + 1e-5 && clear(candidate))
            .find_map(|candidate| with_label(candidate.to_vec()))
    })
}

fn refine_fixed(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    mut obstacles: Vec<Obstacle>,
    borders: &[Rect],
    preserve: Option<&BTreeSet<Id>>,
    preserve_lanes: bool,
    free_actor_sides: bool,
) {
    let mut used = preserve
        .into_iter()
        .flatten()
        .flat_map(|id| {
            placed.edges[id]
                .route
                .windows(2)
                .map(|pair| (pair[0], pair[1]))
        })
        .chain(
            placed
                .notes
                .values()
                .flat_map(|note| note.leader.windows(2).map(|p| (p[0], p[1]))),
        )
        .collect::<Vec<_>>();
    for edge in &graph.edges {
        let Some(native) = placed.edges.get(&edge.id) else {
            continue;
        };
        if preserve.is_some_and(|ids| ids.contains(&edge.id)) {
            continue;
        }
        if graph.row_anchors.contains_key(&edge.id) {
            used.extend(native.route.windows(2).map(|p| (p[0], p[1])));
            continue;
        }
        obstacles.retain(|item| item.kind != ObstacleKind::EdgeLabel(edge.id));
        let route = &native.route;
        let neighbors = (preserve_lanes && preserve.is_none()).then(|| {
            placed
                .edges
                .iter()
                .filter(|(id, _)| **id != edge.id)
                .map(|(_, geometry)| {
                    simplify(geometry.route.iter().copied())
                        .windows(2)
                        .map(|pair| (pair[0], pair[1]))
                        .collect::<Vec<_>>()
                })
                .chain(placed.notes.values().map(|note| {
                    simplify(note.leader.iter().copied())
                        .windows(2)
                        .map(|pair| (pair[0], pair[1]))
                        .collect::<Vec<_>>()
                }))
                .collect::<Vec<_>>()
        });
        if let Some(neighbors) = &neighbors {
            used.clear();
            used.extend(neighbors.iter().flatten().copied());
        }
        let endpoints = route.first().zip(route.last()).and_then(|(&start, &end)| {
            let &next = route.iter().find(|&&point| distance(start, point) > 1e-5)?;
            let &previous = route
                .iter()
                .rev()
                .find(|&&point| distance(end, point) > 1e-5)?;
            let find_terminal = |id, anchor, adjacent| {
                repair_terminal(
                    id,
                    anchor,
                    adjacent,
                    graph,
                    placed,
                    &obstacles,
                    preserve.is_some(),
                )
                .or_else(|| {
                    free_actor_sides
                        .then(|| actor_side_terminal(id, anchor, graph, placed, &obstacles))
                        .flatten()
                })
            };
            Some((
                find_terminal(edge.from, start, next)?,
                find_terminal(edge.to, end, previous)?,
            ))
        });
        let candidate = endpoints
            .filter(|_| edge.from != edge.to)
            .and_then(|(start, end)| {
                Grid::new(placed.size, &obstacles, start, end, &used, preserve_lanes)?
                    .route(start, end)
            });
        let revised = candidate
            .filter(|route| {
                let original = simplify(native.route.iter().copied());
                route != &original
                    && neighbors
                        .as_ref()
                        .is_none_or(|lanes| preserves_lanes(route, &original, lanes))
                    && (preserve.is_some()
                        || (path_length(route) <= path_length(&original) + EPSILON
                            && route.len() <= original.len()))
            })
            .and_then(|route| {
                let label = if preserve.is_some() {
                    native.label
                } else if let Some(text) = &edge.label {
                    Some(place_label(
                        &route, text.size, placed, edge.id, &obstacles, borders, None,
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
        if let (None, Some(origin), Some(text)) = (preserve, actual.label, &edge.label) {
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
        if neighbors.is_none() {
            used.extend(actual.route.windows(2).map(|pair| (pair[0], pair[1])));
        }
    }
}

struct Grid {
    xs: Vec<f64>,
    ys: Vec<f64>,
    tracks: [Tracks; 2],
}

impl Grid {
    fn new(
        size: Size,
        obstacles: &[Obstacle],
        start: Terminal,
        end: Terminal,
        used: &[(Point, Point)],
        preserve_lanes: bool,
    ) -> Option<Self> {
        let mut xs = vec![
            ROUTE_MARGIN,
            size.width - ROUTE_MARGIN,
            start.stub.x,
            end.stub.x,
        ];
        let mut ys = vec![
            ROUTE_MARGIN,
            size.height - ROUTE_MARGIN,
            start.stub.y,
            end.stub.y,
        ];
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
        if xs.len().saturating_mul(ys.len()) > MAX_GRID_POINTS {
            return None;
        }
        let tracks = [
            Tracks::new(Axis::Horizontal, &xs, &ys, obstacles, used, preserve_lanes),
            Tracks::new(Axis::Vertical, &ys, &xs, obstacles, used, preserve_lanes),
        ];
        Some(Self { xs, ys, tracks })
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

    fn track_index(&self, cell: usize, axis: Axis) -> usize {
        match axis {
            Axis::Horizontal => cell,
            Axis::Vertical => (cell % self.xs.len()) * self.ys.len() + cell / self.xs.len(),
        }
    }

    fn route(&self, start: Terminal, end: Terminal) -> Option<Vec<Point>> {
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
                let index = axis_index(direction);
                let track = self.track_index(cell.min(next_cell), direction);
                if reverses_start
                    || reverses_end
                    || previous[at] / 2 == next_cell
                    || self.tracks[index].blocked[track]
                {
                    continue;
                }
                let next_cost = cost
                    + distance(here, next)
                    + if index == at % 2 { 0.0 } else { TURN_COST }
                    + self.tracks[index].cost[track];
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

/// Each row stores the segment that starts at a coordinate along its axis.
struct Tracks {
    blocked: Vec<bool>,
    cost: Vec<f64>,
}

impl Tracks {
    fn new(
        axis: Axis,
        along: &[f64],
        across: &[f64],
        obstacles: &[Obstacle],
        used: &[(Point, Point)],
        preserve_lanes: bool,
    ) -> Self {
        let width = along.len();
        let size = width * across.len();
        let mut changes = vec![0_i32; size];
        let mut cost = vec![0.0; size];
        if width == 0 {
            return Self {
                blocked: Vec::new(),
                cost,
            };
        }
        let segments = |low, high| {
            let from = along
                .partition_point(|&point| point <= low)
                .saturating_sub(1);
            let until = along.partition_point(|&point| point < high).min(width - 1);
            from..until
        };
        let rows_inside = |low, high| {
            across.partition_point(|&point| point <= low)
                ..across.partition_point(|&point| point < high)
        };
        for obstacle in obstacles {
            let bounds = obstacle.bounds;
            let far = Point {
                x: right(bounds),
                y: bottom(bounds),
            };
            let span = segments(axis.along(bounds.origin), axis.along(far));
            if !span.is_empty() {
                for row in rows_inside(axis.across(bounds.origin), axis.across(far)) {
                    changes[row * width + span.start] += 1;
                    changes[row * width + span.end] -= 1;
                }
            }
        }
        let blocked = changes
            .chunks_exact(width)
            .flat_map(|row| {
                row.iter().scan(0, |active, change| {
                    *active += change;
                    Some(*active != 0)
                })
            })
            .collect();

        // Preserve the original accumulation order and half-open crossing
        // convention. A crossing at a grid cut belongs to the lower segment.
        for &(a, b) in used {
            let (start, end) = (axis.along(a), axis.along(b));
            let (near, far) = (axis.across(a), axis.across(b));
            if close(near, far) {
                let (low, high) = (start.min(end), start.max(end));
                let clearance = if preserve_lanes { 6.0 } else { EPSILON };
                let first = if preserve_lanes {
                    across.partition_point(|&row| row <= near - clearance)
                } else {
                    across.partition_point(|&row| row < near && !close(row, near))
                };
                for (offset, _) in across[first..]
                    .iter()
                    .take_while(|&&row| (row - near).abs() < clearance)
                    .enumerate()
                {
                    let row = first + offset;
                    let weight = if preserve_lanes && close(across[row], near) {
                        12.0
                    } else {
                        3.0
                    };
                    for col in segments(low, high) {
                        let overlap = high.min(along[col + 1]) - low.max(along[col]);
                        cost[row * width + col] += weight * overlap.max(0.0);
                    }
                }
            } else {
                let cut = along.partition_point(|&point| point < start);
                if (1..width).contains(&cut) {
                    for row in rows_inside(near.min(far), near.max(far)) {
                        cost[row * width + cut - 1] += if preserve_lanes { 60.0 } else { 12.0 };
                    }
                }
            }
        }
        Self { blocked, cost }
    }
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
    fixed_viewport: Option<Size>,
) -> Option<Point> {
    locate_label(
        route,
        size,
        placed,
        id,
        LabelLanes {
            obstacles,
            borders,
            gaps: &[EDGE_LABEL_GAP],
        },
        fixed_viewport,
        &[0.5, 0.25, 0.75],
    )
}

struct LabelLanes<'a> {
    obstacles: &'a [Obstacle],
    borders: &'a [Rect],
    gaps: &'a [f64],
}

fn locate_label(
    route: &[Point],
    size: Size,
    placed: &PlacedGraph,
    id: Id,
    lanes: LabelLanes<'_>,
    fixed_viewport: Option<Size>,
    fractions: &[f64],
) -> Option<Point> {
    let mut segments: Vec<_> = route.windows(2).collect();
    segments.sort_by(|a, b| distance(b[0], b[1]).total_cmp(&distance(a[0], a[1])));
    let viewport = fixed_viewport.unwrap_or(placed.size);
    let inset = if fixed_viewport.is_some() {
        LABEL_INSET
    } else {
        CLEARANCE
    };
    let mut expanded: Option<(f64, Point)> = None;
    for pair in segments {
        let [a, b] = [pair[0], pair[1]];
        for &fraction in fractions {
            let at = Point {
                x: a.x + fraction * (b.x - a.x),
                y: a.y + fraction * (b.y - a.y),
            };
            let offsets = |gap| match axis(a, b) {
                Axis::Horizontal => [
                    Point {
                        x: -size.width / 2.0,
                        y: -size.height - gap,
                    },
                    Point {
                        x: -size.width / 2.0,
                        y: gap,
                    },
                ],
                Axis::Vertical => [
                    Point {
                        x: -size.width - gap,
                        y: -size.height / 2.0,
                    },
                    Point {
                        x: gap,
                        y: -size.height / 2.0,
                    },
                ],
            };
            for offset in lanes.gaps.iter().copied().flat_map(offsets) {
                let origin = at.offset(offset);
                let rect = Rect { origin, size };
                let area = padded(rect, CLEARANCE);
                if origin.x >= inset - 1e-5
                    && origin.y >= inset - 1e-5
                    && lanes
                        .obstacles
                        .iter()
                        .all(|obstacle| !overlaps(area, obstacle.bounds))
                    && lanes
                        .borders
                        .iter()
                        .all(|&border| !crosses_border(area, border))
                    && route.windows(2).all(|pair| !hits(pair[0], pair[1], area))
                    && placed.notes.values().all(|note| {
                        note.leader
                            .windows(2)
                            .all(|pair| !hits(pair[0], pair[1], area))
                    })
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
                    let growth = (right(rect) + inset - viewport.width).max(0.0)
                        + (bottom(rect) + inset - viewport.height).max(0.0);
                    if growth <= 1e-5 {
                        return Some(origin);
                    }
                    if fixed_viewport.is_none() && expanded.is_none_or(|(best, _)| growth < best) {
                        expanded = Some((growth, origin));
                    }
                }
            }
        }
    }
    expanded.map(|(_, origin)| origin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorter_fixed_route_cannot_cut_across_or_merge_with_a_neighbor() {
        let point = |x, y| Point { x, y };
        let neighbors = vec![vec![(point(8.0, 0.0), point(8.0, 20.0))]];
        let original = [point(0.0, 0.0), point(0.0, 25.0), point(20.0, 25.0)];
        let crossing = [point(0.0, 0.0), point(0.0, 10.0), point(20.0, 10.0)];
        let close = [point(0.0, 0.0), point(6.0, 0.0), point(6.0, 20.0)];
        assert!(!preserves_lanes(&crossing, &original, &neighbors));
        assert!(!preserves_lanes(&close, &original, &neighbors));
        assert!(preserves_lanes(&original, &original, &neighbors));
    }

    #[test]
    fn shorter_terminal_leg_cannot_resize_a_socket() {
        let p = |x, y| Point { x, y };
        let original = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 20.0), p(40.0, 20.0)];
        let shorter = [p(0.0, 0.0), p(3.0, 0.0), p(3.0, 20.0), p(40.0, 20.0)];
        let full_radius = [p(0.0, 0.0), p(8.0, 0.0), p(8.0, 20.0), p(40.0, 20.0)];
        assert!(!same_terminals(&original, &shorter));
        assert!(same_terminals(&original, &full_radius));
    }

    #[test]
    fn native_clearance_keeps_clear_shafts_and_repairs_a_heading_intrusion() {
        use diagrs_structural::presentation::{
            LabelContent, MeasuredLabel, MeasuredNode, PlacedEdge, PlacedNode,
        };
        use diagrs_structural::LabelAlignment;

        let mut graph = MeasuredGraph::default();
        let mut placed = PlacedGraph {
            size: Size {
                width: 140.0,
                height: 110.0,
            },
            ..PlacedGraph::default()
        };
        let point = |x, y| Point { x, y };
        let mut add_node = |id, parent: Option<usize>, x, y, width, height| {
            let size = Size { width, height };
            let id = Id(id);
            graph.nodes.push(MeasuredNode {
                id,
                parent: parent.map(Id),
                size,
                labels: Vec::new(),
                label_alignment: LabelAlignment::Center,
                label_left_inset: LABEL_INSET,
                component_symbol: None,
                interface_diameter: None,
                external_glyph: None,
                caption_anchor: false,
            });
            placed.nodes.insert(
                id,
                PlacedNode {
                    bounds: Rect {
                        origin: point(x, y),
                        size,
                    },
                    labels: Vec::new(),
                },
            );
        };
        add_node(0, None, 10.0, 20.0, 20.0, 20.0);
        add_node(1, None, 110.0, 20.0, 20.0, 20.0);
        add_node(2, None, 10.0, 70.0, 20.0, 20.0);
        add_node(3, None, 110.0, 70.0, 20.0, 20.0);
        add_node(4, None, 50.0, 15.0, 40.0, 80.0);
        add_node(5, Some(4), 60.0, 56.0, 20.0, 10.0);
        graph.unshifted_headings.insert(Id(4));
        graph.nodes[4].labels.push(MeasuredLabel {
            size: Size {
                width: 24.0,
                height: 12.0,
            },
            content: LabelContent::Inline(Vec::new()),
        });
        placed
            .nodes
            .get_mut(&Id(4))
            .unwrap()
            .labels
            .push(point(58.0, 25.0));

        let obstructed = vec![point(30.0, 30.0), point(110.0, 30.0)];
        let clear = vec![point(30.0, 80.0), point(110.0, 80.0)];
        for (id, from, to, route) in [(6, 0, 1, &obstructed), (7, 2, 3, &clear)] {
            graph.edges.push(MeasuredEdge {
                id: Id(id),
                from: Id(from),
                to: Id(to),
                hidden: false,
                no_rank: false,
                track: None,
                direction: None,
                label: None,
            });
            placed.edges.insert(
                Id(id),
                PlacedEdge {
                    route: route.clone(),
                    label: None,
                },
            );
        }
        // A ranked hidden link has no shaft to reserve during the repair.
        graph.edges.push(MeasuredEdge {
            id: Id(8),
            hidden: true,
            ..graph.edges[0].clone()
        });
        let shapes = obstacles(&graph, &placed);
        assert!(!native_shaft_clear(
            &graph.edges[0],
            &obstructed,
            &shapes,
            &BTreeSet::new()
        ));
        assert!(repair_native_shaft_clearance(&graph, &mut placed));
        assert_eq!(placed.edges[&Id(7)].route, clear);
        let repaired = &placed.edges[&Id(6)].route;
        assert_ne!(*repaired, obstructed);
        assert_eq!(repaired.first(), obstructed.first());
        assert_eq!(repaired.last(), obstructed.last());
        assert!(native_shaft_clear(
            &graph.edges[0],
            repaired,
            &shapes,
            &BTreeSet::new()
        ));

        // The narrow gap crosses heading clearance but leaves the measured
        // text intact. A smaller gap still needs the original detour.
        for (top, extent, should_restore) in
            [(32.5, 1.5, true), (31.0, 1.5, false), (32.5, 2.5, false)]
        {
            graph.edge_shaft_extents.insert(Id(6), extent);
            placed.nodes.get_mut(&Id(4)).unwrap().labels[0].y = top;
            placed.edges.get_mut(&Id(6)).unwrap().route = obstructed.clone();
            let native = placed.clone();
            assert!(repair_native_shaft_clearance(&graph, &mut placed));
            let detour = placed.edges[&Id(6)].route.clone();
            assert!(detour.len() >= obstructed.len() + 2);
            restore_heading_routes(&graph, &mut placed, &native);
            let restored = &placed.edges[&Id(6)].route;
            if should_restore {
                assert_eq!(*restored, obstructed);
            } else {
                assert!(restored.len() >= obstructed.len() + 2);
            }
            assert!(same_terminals(restored, &obstructed));
            assert_eq!(placed.edges[&Id(7)].route, clear);
        }
        assert!(!quality(&placed).contacts);
    }

    #[test]
    fn track_index_matches_segment_clearance_and_congestion() {
        let coords = [-4.0, 0.0, 1.0, 3.0, 4.0, 8.0, 10.0];
        let point = |x, y| Point { x, y };
        let obstacles =
            [(0.0, 0.0, 3.0, 8.0), (1.0, -4.0, 4.0, 2.0)].map(|(x, y, width, height)| Obstacle {
                bounds: Rect {
                    origin: point(x, y),
                    size: Size { width, height },
                },
                kind: ObstacleKind::Solid,
            });
        let used = [
            (point(-2.0, 1.0), point(8.0, 1.0)),
            (point(3.0, 8.0), point(3.0, -1.0)),
            (point(7.0, 3.0), point(1.0, 3.0)),
            (point(3.0, 4.0), point(3.0, 4.0)),
            (point(3.0, 1.0 + 1e-6), point(4.0, 1.0 + 1e-6)),
        ];
        for axis in [Axis::Horizontal, Axis::Vertical] {
            let indexed = Tracks::new(axis, &coords, &coords, &obstacles, &used, false);
            for (row, cross) in coords.iter().copied().enumerate() {
                for (column, pair) in coords.windows(2).enumerate() {
                    let [start, end] = [pair[0], pair[1]];
                    let slot = row * coords.len() + column;
                    let a = axis.at(start, cross);
                    let b = axis.at(end, cross);
                    let expected_block = obstacles.iter().any(|item| hits(a, b, item.bounds));
                    assert_eq!(indexed.blocked[slot], expected_block, "{a:?} → {b:?}");
                    let expected_cost: f64 = used
                        .iter()
                        .map(|&(c, d)| {
                            let (c_y, d_y) = (axis.across(c), axis.across(d));
                            let (c_x, d_x) = (axis.along(c), axis.along(d));
                            if close(c_y, d_y) && close(c_y, cross) {
                                3.0 * (end.min(c_x.max(d_x)) - start.max(c_x.min(d_x))).max(0.0)
                            } else if !close(c_y, d_y)
                                && start < c_x
                                && c_x <= end
                                && c_y.min(d_y) < cross
                                && cross < c_y.max(d_y)
                            {
                                12.0
                            } else {
                                0.0
                            }
                        })
                        .sum();
                    assert_eq!(indexed.cost[slot], expected_cost, "{a:?} → {b:?}");
                }
            }
        }
    }
}
