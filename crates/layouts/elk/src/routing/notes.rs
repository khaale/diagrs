//! Place measured note bodies against a fixed structural layout.

use std::collections::BTreeSet;

use diagrs_graphics::{PlacedNote, Point, Rect, Size};
use diagrs_structural::presentation::{MeasuredGraph, MeasuredNote, PlacedGraph, Side};

use super::{
    bottom, hits, label_obstacle, lane_interaction, obstacles, overlaps, padded, path_length,
    right, simplify, Axis, ObstacleKind, CLEARANCE,
};

const NOTE_GAP: f64 = 20.0;
const MAX_OFFSET: f64 = 384.0;

pub(crate) fn place(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    centered_only: bool,
    maximum_area: f64,
) -> bool {
    let mut trial = placed.clone();
    for note in &graph.notes {
        let Some(target) = trial.nodes.get(&note.target).map(|node| node.bounds) else {
            return false;
        };
        let old = trial.notes.get(&note.annotation);
        // A following note can stay centered on the next rank. An
        // incoming note should remain visually distinct from that rank.
        if centered_only
            && (!matches!(note.side, Side::West | Side::North)
                || old.is_some_and(|old| !cross_axis_centered(note, target, old.bounds)))
        {
            continue;
        }
        if let Some(mut new) = search(graph, &trial, note, target, old) {
            if graph
                .nodes
                .iter()
                .any(|node| node.id == note.target && node.interface_diameter.is_some())
            {
                new.leader[0] = crate::interface_anchor(new.leader[0], new.leader[1], target);
            }
            trial.notes.insert(note.annotation, new);
        } else if !centered_only {
            return false;
        }
    }
    enclose_notes(&mut trial);
    if trial.size.width * trial.size.height > maximum_area
        || !crate::compound_bounds_clear(graph, &trial)
        || !crate::shafts_fit_viewport(&trial)
        || !crate::dense_route_budget(&trial)
        || !super::note_leaders_clear(graph, &trial)
    {
        return false;
    }
    *placed = trial;
    true
}

fn center(rect: Rect) -> Point {
    rect.origin.offset(Point {
        x: rect.size.width / 2.0,
        y: rect.size.height / 2.0,
    })
}

fn side_axis(side: Side) -> (Axis, bool) {
    match side {
        Side::East => (Axis::Horizontal, true),
        Side::West => (Axis::Horizontal, false),
        Side::South => (Axis::Vertical, true),
        Side::North => (Axis::Vertical, false),
    }
}

/// Native note edges can rank toward the requested side but arrive on another
/// face. Require actual body separation and a leader on the authored side.
pub(crate) fn native_sides_clear(graph: &MeasuredGraph, placed: &PlacedGraph) -> bool {
    graph.notes.iter().all(|note| {
        let Some((geometry, node)) = placed
            .notes
            .get(&note.annotation)
            .zip(placed.nodes.get(&note.target))
        else {
            return false;
        };
        let target = node.bounds;
        let body = geometry.bounds;
        let separated = match note.side {
            Side::West => right(body) <= target.origin.x,
            Side::East => right(target) <= body.origin.x,
            Side::North => bottom(body) <= target.origin.y,
            Side::South => bottom(target) <= body.origin.y,
        };
        let Some(&anchor) = geometry.leader.first() else {
            return false;
        };
        separated
            && (crate::on_side(anchor, target, note.side) || {
                // A circle's contact can sit inside the enclosing rectangle.
                let (axis, after) = side_axis(note.side);
                let outward = geometry
                    .leader
                    .iter()
                    .find(|&&point| point != anchor)
                    .is_some_and(|&next| {
                        crate::close(axis.across(anchor), axis.across(next))
                            && (axis.along(anchor) < axis.along(next)) == after
                    });
                outward
                    && graph
                        .nodes
                        .iter()
                        .any(|node| node.id == note.target && node.interface_diameter.is_some())
            })
    })
}

fn cross_axis_centered(note: &MeasuredNote, target: Rect, body: Rect) -> bool {
    let (axis, _) = side_axis(note.side);
    (axis.along(center(target)) - axis.along(center(body))).abs() < 1.0
}

fn search(
    graph: &MeasuredGraph,
    placed: &PlacedGraph,
    note: &MeasuredNote,
    target: Rect,
    old: Option<&PlacedNote>,
) -> Option<PlacedNote> {
    let (axis, after) = side_axis(note.side);
    let extent = |size: Size| Point {
        x: size.width,
        y: size.height,
    };
    let measure = extent(note.size);
    let target_size = extent(target.size);
    let target_face = axis.along(target.origin) + if after { axis.along(target_size) } else { 0.0 };
    let note_span = axis.along(measure);
    let note_cross = axis.across(measure);
    let cross_center = axis.across(center(target));
    let preferred = old.map_or(cross_center, |old| axis.across(center(old.bounds)));
    let viewport = extent(placed.size);
    let groups: BTreeSet<_> = graph.nodes.iter().filter_map(|node| node.parent).collect();

    // Root-level note bodies stay out of packages as well as cards and labels.
    // Connector strokes can cross package frames, with headings reserved separately.
    let occupied: Vec<_> = obstacles(graph, placed)
        .into_iter()
        .filter(|item| item.kind != ObstacleKind::Note(note.annotation))
        .chain(
            graph
                .edges
                .iter()
                .filter_map(|edge| label_obstacle(edge, placed)),
        )
        .collect();
    let outward_face = occupied
        .iter()
        .filter(|item| item.kind == ObstacleKind::GlyphLabel(note.target))
        .fold(target_face, |face, label| {
            let from = axis.along(label.bounds.origin);
            if after {
                face.max(from + axis.along(extent(label.bounds.size)))
            } else {
                face.min(from)
            }
        });
    let mut bodies: Vec<_> = occupied.iter().map(|item| item.bounds).collect();
    bodies.extend(
        groups
            .iter()
            .map(|id| padded(placed.nodes[id].bounds, CLEARANCE)),
    );
    let strokes: Vec<_> = placed
        .edges
        .values()
        .map(|edge| edge.route.as_slice())
        .chain(
            placed
                .notes
                .iter()
                .filter(|(&id, _)| id != note.annotation)
                .map(|(_, note)| note.leader.as_slice()),
        )
        .map(|route| {
            simplify(route.iter().copied())
                .windows(2)
                .map(|pair| (pair[0], pair[1]))
                .collect::<Vec<_>>()
        })
        .collect();
    bodies.extend(strokes.iter().flatten().map(|(a, b)| {
        padded(
            Rect {
                origin: Point {
                    x: a.x.min(b.x),
                    y: a.y.min(b.y),
                },
                size: Size {
                    width: (a.x - b.x).abs(),
                    height: (a.y - b.y).abs(),
                },
            },
            CLEARANCE + 0.5,
        )
    }));
    let mut best: Option<(f64, PlacedNote)> = None;
    for gap in [0.0, 16.0, 32.0, 64.0, 96.0, 128.0, 192.0, 256.0, MAX_OFFSET] {
        let near = outward_face
            + if after {
                NOTE_GAP + gap
            } else {
                -NOTE_GAP - gap
            };
        let along = if after { near } else { near - note_span };
        let mut slots = vec![
            preferred - note_cross / 2.0,
            cross_center - note_cross / 2.0,
            axis.across(target.origin) - note_cross - NOTE_GAP,
            axis.across(target.origin) + axis.across(target_size) + NOTE_GAP,
        ];
        slots.extend(
            [-0.25, -0.125, 0.125, 0.25]
                .map(|step| cross_center - note_cross / 2.0 + step * axis.across(target_size)),
        );
        let furthest = along + note_span;
        for body in &bodies {
            let from = axis.along(body.origin);
            let span = axis.along(extent(body.size));
            if from < furthest && from + span > along {
                let edge = axis.across(body.origin);
                slots.extend([edge - note_cross, edge + axis.across(extent(body.size))]);
            }
        }
        slots.sort_by(f64::total_cmp);
        slots.dedup();
        for cross in slots {
            let bounds = Rect {
                origin: axis.at(along, cross),
                size: note.size,
            };
            let expansion: f64 = [
                0.0_f64.max(-bounds.origin.x),
                0.0_f64.max(-bounds.origin.y),
                0.0_f64.max(right(bounds) - viewport.x),
                0.0_f64.max(bottom(bounds) - viewport.y),
            ]
            .into_iter()
            .sum();
            if expansion > MAX_OFFSET + note_span
                || bodies.iter().any(|&item| overlaps(bounds, item))
            {
                continue;
            }

            let entry = axis.at(near, axis.across(center(bounds)));
            let position_cost =
                (cross + note_cross / 2.0 - preferred).abs() * 0.4 + expansion * 1.5;
            let min = axis.across(target.origin);
            let max = min + axis.across(target_size);
            let start = [
                cross_center,
                axis.across(entry)
                    .clamp(min + 0.25 * (max - min), max - 0.25 * (max - min)),
            ];
            for tangent in start {
                let anchor = axis.at(target_face, tangent);
                let option = |middle| {
                    [
                        anchor,
                        axis.at(middle, tangent),
                        axis.at(middle, axis.across(entry)),
                        entry,
                    ]
                };
                for middle in [
                    f64::midpoint(target_face, near),
                    target_face + (near - target_face).signum() * (NOTE_GAP / 2.0),
                    near - (near - target_face).signum() * (NOTE_GAP / 2.0),
                ] {
                    let points = option(middle);
                    consider(
                        &mut best,
                        note,
                        bounds,
                        &points,
                        &occupied,
                        &strokes,
                        position_cost,
                    );
                }
            }
            // The body can sit on the authored side while the leader
            // departs from an adjacent face, as with a cross-layer attachment.
            let tangential = axis.along(center(target));
            for (approach, start, end) in [(false, min, cross + note_cross), (true, max, cross)] {
                let separation = end - start;
                if if approach {
                    separation < NOTE_GAP
                } else {
                    separation > -NOTE_GAP
                } {
                    continue;
                }
                let native_anchor = old
                    .and_then(|note| note.leader.first())
                    .filter(|point| (axis.across(**point) - start).abs() < 1e-5);
                let anchor = native_anchor.copied().unwrap_or(axis.at(tangential, start));
                let tangent = axis.along(anchor);
                let entry_along = axis.along(center(bounds));
                let step = separation.signum() * (NOTE_GAP / 2.0);
                for middle in [start + step, f64::midpoint(start, end), end - step] {
                    let points = [
                        anchor,
                        axis.at(tangent, middle),
                        axis.at(entry_along, middle),
                        axis.at(entry_along, end),
                    ];
                    consider(
                        &mut best,
                        note,
                        bounds,
                        &points,
                        &occupied,
                        &strokes,
                        position_cost,
                    );
                }
            }
        }
    }
    best.map(|(_, note)| note)
}

fn consider(
    best: &mut Option<(f64, PlacedNote)>,
    note: &MeasuredNote,
    bounds: Rect,
    points: &[Point],
    occupied: &[super::Obstacle],
    strokes: &[Vec<(Point, Point)>],
    position_cost: f64,
) {
    let route = simplify(points.iter().copied());
    if route.len() < 2
        || route.windows(2).any(|p| {
            occupied.iter().any(|item| {
                item.kind != ObstacleKind::Shape(note.target) && hits(p[0], p[1], item.bounds)
            })
        })
    {
        return;
    }
    let mut crossings = 0;
    for other in strokes {
        let interaction = lane_interaction(&route, other);
        if interaction.contacts != 0 || interaction.close_length > 0.001 {
            return;
        }
        crossings += interaction.crossings;
    }
    let score = path_length(&route) + 32.0 * crossings as f64 + position_cost;
    if best.as_ref().is_none_or(|(prior, _)| score < *prior) {
        *best = Some((
            score,
            PlacedNote {
                bounds,
                leader: route,
            },
        ));
    }
}

fn enclose_notes(placed: &mut PlacedGraph) {
    let mut lo = Point::default();
    let mut hi = Point {
        x: placed.size.width,
        y: placed.size.height,
    };
    for note in placed.notes.values() {
        lo.x = lo.x.min(note.bounds.origin.x - 10.0);
        lo.y = lo.y.min(note.bounds.origin.y - 10.0);
        hi.x = hi.x.max(right(note.bounds) + 10.0);
        hi.y = hi.y.max(bottom(note.bounds) + 10.0);
    }
    placed.size = Size {
        width: hi.x - lo.x,
        height: hi.y - lo.y,
    };
    if lo == Point::default() {
        return;
    }
    let translate = |point: &mut Point| {
        point.x -= lo.x;
        point.y -= lo.y;
    };
    for node in placed.nodes.values_mut() {
        translate(&mut node.bounds.origin);
        node.labels.iter_mut().for_each(translate);
    }
    for port in placed.ports.values_mut() {
        translate(&mut port.bounds.origin);
        translate(&mut port.anchor);
        translate(&mut port.label);
    }
    for edge in placed.edges.values_mut() {
        edge.route.iter_mut().for_each(translate);
        edge.label.iter_mut().for_each(translate);
    }
    for labels in placed.endpoint_labels.values_mut() {
        labels.iter_mut().flatten().for_each(translate);
    }
    for note in placed.notes.values_mut() {
        translate(&mut note.bounds.origin);
        note.leader.iter_mut().for_each(translate);
    }
}

#[cfg(test)]
mod tests {
    use diagrs_graphics::OccurrenceId;
    use diagrs_structural::presentation::{MeasuredNode, PlacedEdge, PlacedNode, LABEL_INSET};

    use super::*;

    #[test]
    fn west_note_uses_clear_measured_geometry_without_moving_the_shaft() {
        let target = OccurrenceId(0);
        let edge = OccurrenceId(1);
        let bounds = Rect {
            origin: Point { x: 140.0, y: 120.0 },
            size: Size {
                width: 40.0,
                height: 40.0,
            },
        };
        let graph = MeasuredGraph {
            nodes: vec![MeasuredNode {
                id: target,
                parent: None,
                size: bounds.size,
                labels: Vec::new(),
                label_alignment: Default::default(),
                label_left_inset: LABEL_INSET,
                component_symbol: None,
                interface_diameter: None,
                external_glyph: None,
                caption_anchor: false,
            }],
            notes: vec![MeasuredNote {
                annotation: 0,
                target,
                side: Side::West,
                size: Size {
                    width: 70.0,
                    height: 35.0,
                },
            }],
            ..MeasuredGraph::default()
        };
        let shaft = vec![Point { x: 110.0, y: 125.0 }, Point { x: 110.0, y: 155.0 }];
        let mut placement = PlacedGraph {
            size: Size {
                width: 300.0,
                height: 300.0,
            },
            nodes: [(
                target,
                PlacedNode {
                    bounds,
                    labels: Vec::new(),
                },
            )]
            .into(),
            edges: [(
                edge,
                PlacedEdge {
                    route: shaft.clone(),
                    label: None,
                },
            )]
            .into(),
            ..PlacedGraph::default()
        };

        assert!(place(&graph, &mut placement, false, 135_000.0));
        let note = &placement.notes[&0];
        assert!(right(note.bounds) < bounds.origin.x);
        assert_eq!(note.bounds.size, graph.notes[0].size);
        assert_eq!(placement.nodes[&target].bounds, bounds);
        assert_eq!(placement.edges[&edge].route, shaft);
        let tip = note.leader[0];
        assert!(tip.x == bounds.origin.x || tip.y == bounds.origin.y || tip.y == bottom(bounds));
        assert!(super::super::note_leaders_clear(&graph, &placement));
    }

    #[test]
    fn missing_note_target_leaves_the_placement_untouched() {
        let graph = MeasuredGraph {
            notes: vec![MeasuredNote {
                annotation: 0,
                target: OccurrenceId(40),
                side: Side::West,
                size: Size {
                    width: 70.0,
                    height: 35.0,
                },
            }],
            ..MeasuredGraph::default()
        };
        let mut placement = PlacedGraph::default();
        assert!(!place(&graph, &mut placement, false, 135_000.0));
        assert!(placement.notes.is_empty());
    }
}
