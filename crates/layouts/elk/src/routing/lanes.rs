//! Separate long, nearly coincident shafts after their terminals are fixed.

use diagrs_graphics::{OccurrenceId, Point, Rect, Size};
use diagrs_structural::presentation::{MeasuredGraph, PlacedGraph};

use super::{
    axis, close, hits, label_obstacle, obstacles, path_length, simplify, Axis, Obstacle,
    ObstacleKind, ROUTE_MARGIN, TERMINAL_GAP,
};

const SPACING: f64 = 6.0;
const MIN_RUN: f64 = 30.0;
const MIN_EDGES: usize = 32;
const MAX_EDGES: usize = 256;
const MAX_SEGMENTS: usize = 4096;
const MAX_RUNS: usize = 256;
const TRACK_STEPS: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Meeting {
    Crossing,
    Contact,
}

#[derive(Clone, Copy)]
struct Run {
    axis: Axis,
    lane: f64,
    low: f64,
    high: f64,
}

impl Run {
    fn new(a: Point, b: Point) -> Self {
        let axis = axis(a, b);
        let (start, end) = (axis.along(a), axis.along(b));
        Self {
            axis,
            lane: axis.across(a),
            low: start.min(end),
            high: start.max(end),
        }
    }

    fn overlap(self, peer: Self) -> f64 {
        (self.high.min(peer.high) - self.low.max(peer.low)).max(0.0)
    }

    fn crowding(self, foreign: &[Run]) -> f64 {
        foreign
            .iter()
            .filter(|peer| peer.axis == self.axis)
            .map(|&peer| {
                let distance = (self.lane - peer.lane).abs();
                self.overlap(peer) * (SPACING - distance).max(0.0)
            })
            .sum()
    }

    fn overtakes(self, next_lane: f64, foreign: &[Run]) -> bool {
        foreign.iter().any(|&peer| {
            peer.axis == self.axis
                && !(close(self.lane, peer.lane) || close(next_lane, peer.lane))
                && (self.lane - peer.lane).is_sign_positive()
                    != (next_lane - peer.lane).is_sign_positive()
                && self.overlap(peer) > 0.0
        })
    }

    fn meeting(self, peer: Self) -> Option<Meeting> {
        if self.axis == peer.axis {
            return (close(self.lane, peer.lane)
                && self.high + 1e-5 >= peer.low
                && peer.high + 1e-5 >= self.low)
                .then_some(Meeting::Contact);
        }
        let within = |at, low, high| low - 1e-5 <= at && at <= high + 1e-5;
        let inside = |at, low, high| low + 1e-5 < at && at < high - 1e-5;
        (within(peer.lane, self.low, self.high) && within(self.lane, peer.low, peer.high)).then(
            || {
                if inside(peer.lane, self.low, self.high) && inside(self.lane, peer.low, peer.high)
                {
                    Meeting::Crossing
                } else {
                    Meeting::Contact
                }
            },
        )
    }
}

fn runs(points: &[Point]) -> impl DoubleEndedIterator<Item = Run> + '_ {
    points.windows(2).map(|pair| Run::new(pair[0], pair[1]))
}

// Reserve the approach to a foreign terminal. This uses the routing gap
// and leaves the presenter free to choose the marker drawn in that space.
fn terminal_zone(adjacent: Point, tip: Point) -> Rect {
    let axis = axis(adjacent, tip);
    let at = axis.along(tip);
    let setback = TERMINAL_GAP.copysign(axis.along(adjacent) - at);
    Rect {
        origin: axis.at(at.min(at + setback), axis.across(tip) - TERMINAL_GAP / 2.0),
        size: Size {
            width: TERMINAL_GAP,
            height: TERMINAL_GAP,
        },
    }
}

fn terminal_zones(points: &[Point]) -> Option<[Rect; 2]> {
    let [start, next, ..] = points else {
        return None;
    };
    let [.., previous, tip] = points else {
        unreachable!("both endpoints are present");
    };
    Some([terminal_zone(*next, *start), terminal_zone(*previous, *tip)])
}

fn enters_terminal_zone(old: Run, next: Run, pair: &[Point], zone: Rect) -> bool {
    if !hits(pair[0], pair[1], zone) {
        return false;
    }
    let low = next.axis.along(zone.origin);
    let high = low + TERMINAL_GAP;
    // The part already inside the zone may shrink, but must stay on the
    // same stroke. This also protects shared terminals without moving them.
    old.axis != next.axis
        || !close(old.lane, next.lane)
        || next.low.max(low) < old.low - 1e-5
        || next.high.min(high) > old.high + 1e-5
}

pub(super) fn spread(graph: &MeasuredGraph, placed: &mut PlacedGraph) {
    if !(MIN_EDGES..=MAX_EDGES).contains(&placed.edges.len())
        || placed
            .edges
            .values()
            .map(|edge| edge.route.len())
            .sum::<usize>()
            > MAX_SEGMENTS
    {
        return;
    }
    let mut occupied = obstacles(graph, placed);
    occupied.extend(
        graph
            .edges
            .iter()
            .filter_map(|edge| label_obstacle(edge, placed)),
    );
    let mut budget = MAX_RUNS;
    // Keep source order so accepted edits and equal-cost choices are reproducible.
    let mut routes: Vec<_> = graph
        .edges
        .iter()
        .filter_map(|edge| {
            let placed_edge = placed.edges.get(&edge.id)?;
            Some((edge, simplify(placed_edge.route.iter().copied())))
        })
        .collect();
    // End positions and approach sides do not change during the pass.
    let terminals: Vec<_> = routes
        .iter()
        .map(|(_, path)| terminal_zones(path))
        .collect();
    for index in 0..routes.len() {
        let (edge, original) = &routes[index];
        if edge.label.is_some() || edge.from == edge.to || original.len() < 4 || budget == 0 {
            continue;
        }
        let mut route = original.clone();
        let foreign: Vec<_> = routes
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index)
            .flat_map(|(_, (_, path))| runs(path))
            .collect();
        let foreign_terminals: Vec<_> = terminals
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index)
            .filter_map(|(_, &terminal)| terminal)
            .flatten()
            .collect();
        let channel = Channel {
            foreign: &foreign,
            foreign_terminals: &foreign_terminals,
            obstacles: &occupied,
            size: placed.size,
            max_length: path_length(&route) + 2.0 * SPACING,
            endpoints: [edge.from, edge.to],
        };
        for i in 1..route.len() - 2 {
            let primary = Run::new(route[i], route[i + 1]);
            if budget == 0
                || primary.high - primary.low < MIN_RUN
                || primary.crowding(&foreign) < SPACING
            {
                continue;
            }
            budget -= 1;
            let Some(replacement) = channel.separate(&route, i, primary) else {
                continue;
            };
            route[i..i + 2].copy_from_slice(&replacement);
        }
        if route != *original {
            placed
                .edges
                .get_mut(&edge.id)
                .expect("route is present")
                .route = route.clone();
            routes[index].1 = route;
        }
    }
}

struct Channel<'a> {
    foreign: &'a [Run],
    foreign_terminals: &'a [Rect],
    obstacles: &'a [Obstacle],
    size: Size,
    max_length: f64,
    endpoints: [OccurrenceId; 2],
}

impl Channel<'_> {
    fn separate(&self, route: &[Point], index: usize, run: Run) -> Option<[Point; 2]> {
        let foreign = self.foreign;
        let a = route[index - 1];
        let b = route[index];
        let c = route[index + 1];
        let d = route[index + 2];
        let local = [a, b, c, d];
        let old = [Run::new(a, b), run, Run::new(c, d)];
        let mut best = old.iter().map(|r| r.crowding(foreign)).sum::<f64>();
        let rest_length = path_length(route) - path_length(&local);
        let extent = run.axis.across(Point {
            x: self.size.width,
            y: self.size.height,
        });
        let pos = run.axis.across(a);
        let end = run.axis.across(d);
        // Keep enough straight shaft for a marker. A bend must not be
        // pulled into an existing short terminal leg either.
        let min_departure = if index == 1 {
            (run.lane - pos).abs().min(TERMINAL_GAP)
        } else {
            0.0
        };
        let min_arrival = if index + 3 == route.len() {
            (end - run.lane).abs().min(TERMINAL_GAP)
        } else {
            0.0
        };
        let mut replacement = None;
        for step in (1..=TRACK_STEPS).flat_map(|step| [step, -step]) {
            let lane = run.lane + f64::from(step) * SPACING;
            // Extending either leg keeps its direction, including the terminal stubs.
            if !(ROUTE_MARGIN..=extent - ROUTE_MARGIN).contains(&lane)
                || (lane - pos) * (run.lane - pos) <= 0.0
                || (end - lane) * (end - run.lane) <= 0.0
                || (lane - pos).abs() + 1e-5 < min_departure
                || (end - lane).abs() + 1e-5 < min_arrival
                || run.overtakes(lane, foreign)
            {
                continue;
            }
            let b = run.axis.at(run.axis.along(b), lane);
            let c = run.axis.at(run.axis.along(c), lane);
            let shifted = [a, b, c, d];
            if rest_length + path_length(&shifted) > self.max_length + 1e-5 {
                continue;
            }
            let next = [Run::new(a, b), Run::new(b, c), Run::new(c, d)];
            let crowding = next.iter().map(|r| r.crowding(foreign)).sum::<f64>();
            if crowding + SPACING > best {
                continue;
            }
            let hits_obstacle = shifted.windows(2).enumerate().any(|(offset, pair)| {
                let terminal = if offset == 0 && index == 1 {
                    Some(self.endpoints[0])
                } else if offset == 2 && index + 3 == route.len() {
                    Some(self.endpoints[1])
                } else {
                    None
                };
                self.obstacles.iter().any(|item| {
                    terminal.is_none_or(|id| item.kind != ObstacleKind::Shape(id))
                        && hits(pair[0], pair[1], item.bounds)
                }) || self
                    .foreign_terminals
                    .iter()
                    .any(|&zone| enters_terminal_zone(old[offset], next[offset], pair, zone))
            });
            if hits_obstacle {
                continue;
            }
            // Check strokes outside the edit, ignoring the two unchanged joints.
            if runs(&route[..index])
                .rev()
                .skip(1)
                .chain(runs(&route[index + 2..]).skip(1))
                .any(|peer| next.iter().any(|r| r.meeting(peer).is_some()))
            {
                continue;
            }
            let creates_conflict = foreign.iter().any(|&peer| {
                let new = next.map(|r| r.meeting(peer));
                new.contains(&Some(Meeting::Contact))
                    || new
                        .iter()
                        .filter(|&&m| m == Some(Meeting::Crossing))
                        .count()
                        > old
                            .iter()
                            .filter(|r| r.meeting(peer) == Some(Meeting::Crossing))
                            .count()
            });
            if creates_conflict {
                continue;
            }
            best = crowding;
            replacement = Some([b, c]);
        }
        replacement
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_runs_without_overtaking_or_reversing_terminal_legs() {
        let p = |x, y| Point { x, y };
        let route = [p(10.0, 0.0), p(10.0, 15.0), p(60.0, 15.0), p(60.0, 40.0)];
        let main = Run::new(route[1], route[2]);
        let peer = Run::new(p(11.0, 16.0), p(59.0, 16.0));
        let occupied = Obstacle {
            bounds: Rect {
                origin: p(15.0, 1.0),
                size: Size {
                    width: 40.0,
                    height: 7.0,
                },
            },
            kind: ObstacleKind::Solid,
        };
        let channel = Channel {
            foreign: &[peer],
            foreign_terminals: &[],
            obstacles: &[occupied],
            size: Size {
                width: 70.0,
                height: 50.0,
            },
            max_length: path_length(&route),
            endpoints: [OccurrenceId(0), OccurrenceId(1)],
        };
        assert_eq!(
            channel.separate(&route, 1, main),
            Some([p(10.0, 9.0), p(60.0, 9.0)])
        );

        // A lane on the other side would pass the existing peer. If the
        // open side contains a heading, leave the original shaft in place.
        let heading = Obstacle {
            bounds: Rect {
                origin: p(15.0, 0.0),
                size: Size {
                    width: 40.0,
                    height: 13.0,
                },
            },
            kind: ObstacleKind::Solid,
        };
        let blocked = Channel {
            obstacles: &[heading],
            ..channel
        };
        assert!(blocked.separate(&route, 1, main).is_none());

        // Reusing the available lane would cross this shaft before it reaches
        // the original lane. The original route remains valid.
        let crossing = Run::new(p(30.0, 0.0), p(30.0, 12.0));
        let blocked = Channel {
            foreign: &[peer, crossing],
            ..channel
        };
        assert!(blocked.separate(&route, 1, main).is_none());
    }
    #[test]
    fn keeps_bends_outside_the_terminal_marker() {
        let p = |x, y| Point { x, y };
        let route = [p(40.0, 10.0), p(20.0, 10.0), p(20.0, 60.0), p(10.0, 60.0)];
        let main = Run::new(route[1], route[2]);
        let peer = Run::new(p(21.0, 11.0), p(21.0, 59.0));
        let channel = Channel {
            foreign: &[peer],
            foreign_terminals: &[],
            obstacles: &[],
            size: Size {
                width: 70.0,
                height: 70.0,
            },
            max_length: path_length(&route),
            endpoints: [OccurrenceId(0), OccurrenceId(1)],
        };
        // Shifting to x=14 leaves 4 px under the arrowhead. The other
        // side would overtake the neighboring shaft.
        assert!(channel.separate(&route, 1, main).is_none());
    }
    #[test]
    fn keeps_shifted_shafts_clear_of_foreign_terminal_approaches() {
        let p = |x, y| Point { x, y };
        let route = [p(10.0, 45.0), p(10.0, 60.0), p(46.0, 60.0), p(46.0, 90.0)];
        let main = Run::new(route[1], route[2]);
        let peer = Run::new(p(11.0, 61.0), p(45.0, 61.0));
        let terminal = [p(20.0, 20.0), p(20.0, 52.0), p(50.0, 52.0)];
        let foreign: Vec<_> = [peer].into_iter().chain(runs(&terminal)).collect();
        let channel = Channel {
            foreign: &foreign,
            foreign_terminals: &[],
            obstacles: &[],
            size: Size {
                width: 70.0,
                height: 100.0,
            },
            max_length: path_length(&route),
            endpoints: [OccurrenceId(0), OccurrenceId(1)],
        };
        assert_eq!(
            channel.separate(&route, 1, main),
            Some([p(10.0, 54.0), p(46.0, 54.0)])
        );
        let zones = terminal_zones(&terminal).unwrap();
        let blocked = Channel {
            foreign_terminals: &zones,
            ..channel
        };
        assert!(blocked.separate(&route, 1, main).is_none());
        let reversed = [terminal[2], terminal[1], terminal[0]];
        let reverse_zones = terminal_zones(&reversed).unwrap();
        let blocked = Channel {
            foreign_terminals: &reverse_zones,
            ..blocked
        };
        assert!(blocked.separate(&route, 1, main).is_none());

        // Reaching into a zone that already contains this shaft must
        // not expose a new part of the terminal.
        let original = Run::new(p(44.0, 54.0), p(48.0, 54.0));
        let extended = [p(43.0, 54.0), p(48.0, 54.0)];
        assert!(enters_terminal_zone(
            original,
            Run::new(extended[0], extended[1]),
            &extended,
            zones[1]
        ));
        let shortened = [p(45.0, 54.0), p(48.0, 54.0)];
        assert!(!enters_terminal_zone(
            original,
            Run::new(shortened[0], shortened[1]),
            &shortened,
            zones[1]
        ));
        let vertical = Run::new(p(42.5, 30.0), p(42.5, 80.0));
        let shifted = [p(48.5, 30.0), p(48.5, 80.0)];
        assert!(enters_terminal_zone(
            vertical,
            Run::new(shifted[0], shifted[1]),
            &shifted,
            zones[1]
        ));
    }
}
