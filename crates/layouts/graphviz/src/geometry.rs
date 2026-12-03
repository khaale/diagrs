use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
};

use diagrs_graphics::{LayoutIssue, LayoutOutput, Point, Rect, Size, Strength};
use diagrs_structural::{
    presentation::{
        CubicPath, CubicSegment, MeasuredEdge, MeasuredNode, PlacedEdge, PlacedGraph, PlacedNode,
        PlacedPort, Side, INTERFACE_LABEL_GAP, LABEL_INSET,
    },
    Direction,
};
use serde_json::Value;

use crate::{Geometry, Input};

const PAD: f64 = 12.0;
const PORT_LABEL_GAP: f64 = 5.0;

pub(super) fn place(
    input: &Input<'_>,
    data: &Value,
    geometry: Geometry,
) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
    let [left, bottom, right, top] = numbers(&data["bb"])?;
    let frame = Frame { left, top };
    let mut placement = PlacedGraph {
        size: Size {
            width: right - left + 2.0 * PAD,
            height: top - bottom + 2.0 * PAD,
        },
        ..PlacedGraph::default()
    };
    let objects = indexed(&data["objects"], "name");
    let edges = indexed(&data["edges"], "id");
    for node in &input.graph.nodes {
        let group = input.is_cluster(node.id);
        let key = if group {
            format!("cluster_{}", node.id.0)
        } else {
            format!("n{}", node.id.0)
        };
        let object = lookup(&objects, &key)?;
        let bounds = if group {
            frame.rect(&object["bb"])?
        } else {
            let size = Size {
                width: number(&object["width"])? * 72.0,
                height: number(&object["height"])? * 72.0,
            };
            let envelope = centered(frame.position(&object["pos"])?, size);
            if let Some(insets) = input.note_insets(node.id) {
                let card = Rect {
                    origin: envelope.origin.offset(Point {
                        x: insets.left,
                        y: insets.top,
                    }),
                    size: Size {
                        width: node.size.width.ceil(),
                        height: node.size.height.ceil(),
                    },
                };
                for lane in &input.graph.note_lanes[&node.id] {
                    placement.notes.extend(lane.place(card));
                }
                card
            } else {
                node.glyph_size()
                    .map(|glyph| Rect {
                        origin: envelope.origin.offset(Point {
                            x: (size.width - glyph.width) / 2.0,
                            y: 0.0,
                        }),
                        size: glyph,
                    })
                    .unwrap_or(envelope)
            }
        };
        placement.nodes.insert(
            node.id,
            PlacedNode {
                bounds,
                labels: node_labels(node, bounds),
            },
        );
    }

    for node in &input.graph.nodes {
        let Some(ports) = input.owner_ports.get(&node.id) else {
            continue;
        };
        let owner = placement.nodes[&node.id].bounds;
        for side in [Side::North, Side::East, Side::South, Side::West] {
            let mut same_side = ports
                .iter()
                .filter(|port| port.side.value == side)
                .map(|port| {
                    let proxy = lookup(&objects, &format!("p{}", port.id.0))?;
                    Ok((*port, frame.position(&proxy["pos"])?))
                })
                .collect::<Result<Vec<_>, LayoutIssue>>()?;
            let vertical = matches!(side, Side::East | Side::West);
            let axis = |point: Point| if vertical { point.y } else { point.x };
            same_side.sort_by(|a, b| axis(a.1).total_cmp(&axis(b.1)));
            let start = axis(owner.origin);
            let length = if vertical {
                owner.size.height
            } else {
                owner.size.width
            };
            let inset = if vertical {
                (node.header_height() + LABEL_INSET).min(length / 2.0)
            } else {
                0.0
            };
            let count = same_side.len();
            for (index, (port, proxy)) in same_side.into_iter().enumerate() {
                let coordinate = if count == 1 && length >= inset + 2.0 * PORT_LABEL_GAP {
                    axis(proxy).clamp(
                        start + inset + PORT_LABEL_GAP,
                        start + length - PORT_LABEL_GAP,
                    )
                } else {
                    start + inset + (length - inset) * (index + 1) as f64 / (count + 1) as f64
                };
                let anchor = match side {
                    Side::North => Point {
                        x: coordinate,
                        y: owner.origin.y,
                    },
                    Side::East => Point {
                        x: right_edge(owner),
                        y: coordinate,
                    },
                    Side::South => Point {
                        x: coordinate,
                        y: bottom_edge(owner),
                    },
                    Side::West => Point {
                        x: owner.origin.x,
                        y: coordinate,
                    },
                };
                let Size { width, height } = port.label.size;
                let offset = match side {
                    Side::North => Point {
                        x: -width / 2.0,
                        y: -height - PORT_LABEL_GAP,
                    },
                    Side::East => Point {
                        x: PORT_LABEL_GAP,
                        y: PORT_LABEL_GAP,
                    },
                    Side::South => Point {
                        x: -width / 2.0,
                        y: PORT_LABEL_GAP,
                    },
                    Side::West => Point {
                        x: -width - PORT_LABEL_GAP,
                        y: PORT_LABEL_GAP,
                    },
                };
                placement.ports.insert(
                    port.id,
                    PlacedPort {
                        bounds: centered(anchor, port.size),
                        anchor,
                        label: anchor.offset(offset),
                    },
                );
            }
        }
    }

    let loop_data = compound_loops(input, &placement, geometry)?;
    let loop_nodes = indexed(&loop_data["objects"], "name");
    let loop_edges = indexed(&loop_data["edges"], "id");
    let mut exterior = Vec::new();
    let mut warnings = Vec::new();
    for edge in &input.graph.edges {
        check_direction(&placement, edge, &mut warnings)?;
        if edge.hidden {
            continue;
        }
        let key = format!("e{}", edge.id.0);
        let compound_loop = input.is_compound_loop(edge);
        let (raw, edge_frame) = if compound_loop {
            let proxy = lookup(&loop_nodes, &format!("n{}", edge.from.0))?;
            let [x, y] = numbers(&proxy["pos"])?;
            let target = center(placement.nodes[&edge.from].bounds);
            let aligned = Frame {
                left: x - target.x + PAD,
                top: y + target.y - PAD,
            };
            (lookup(&loop_edges, &key)?, aligned)
        } else {
            (lookup(&edges, &key)?, frame)
        };
        let mut paths = edge_frame.curves(raw)?;
        if input.reversed(edge) {
            paths = paths.into_iter().rev().map(reversed).collect();
        }
        if input.direct_lateral_diamond(edge) && !input.graph.row_anchors.contains_key(&edge.id) {
            // Use an unobstructed lateral lane when the labelled ends are on
            // the same rank. DOT can detour around its invisible spacer.
            let tip = |owner, east| {
                let card = placement.nodes[&owner].bounds;
                Point {
                    x: if east {
                        right_edge(card)
                    } else {
                        card.origin.x
                    },
                    y: center(card).y,
                }
            };
            let east = input.row_east(edge, true);
            let start = tip(edge.from, east);
            let end = tip(edge.to, input.row_east(edge, false));
            let ordered = if east {
                end.x > start.x
            } else {
                end.x < start.x
            };
            if ordered
                && (start.y - end.y).abs() < 0.05
                && clear_of_cards(input, &placement, &[start, end])
            {
                paths = vec![CubicPath {
                    start,
                    // The presenter starts the shaft behind the diamond.
                    // Keep both controls forward of that trimmed start.
                    segments: vec![CubicSegment {
                        control1: end,
                        control2: end,
                        end,
                    }],
                }];
            }
        }
        if compound_loop {
            // The auxiliary graph uses a correctly sized terminal. Its loop
            // is already clipped, and can extend beyond the main viewport.
            for path in &paths {
                for point in std::iter::once(path.start).chain(
                    path.segments
                        .iter()
                        .flat_map(|segment| [segment.control1, segment.control2, segment.end]),
                ) {
                    exterior.push(Rect {
                        origin: point,
                        size: Size::default(),
                    });
                }
            }
        } else {
            let rows = [true, false].map(|source| {
                let row = input
                    .graph
                    .row_anchors
                    .get(&edge.id)
                    .and_then(|rows| rows[usize::from(!source)])?;
                let owner = if source { edge.from } else { edge.to };
                let bounds = placement.nodes[&owner].bounds;
                let east = input.row_east(edge, source);
                let exact = Point {
                    x: if east {
                        right_edge(bounds)
                    } else {
                        bounds.origin.x
                    },
                    y: bounds.origin.y + row.offset_y,
                };
                Some((exact, bounds, east))
            });
            if let [Some((a, _, a_east)), Some((b, _, b_east))] = rows {
                if input.orthogonal() && a_east == b_east && edge.from != edge.to {
                    // Same-side rows can use one lane outside both cards.
                    // The backend's port-blind vertical path may run through a card.
                    let lane = if a_east {
                        a.x.max(b.x) + 8.0
                    } else {
                        a.x.min(b.x) - 8.0
                    };
                    let points = [a, Point { x: lane, y: a.y }, Point { x: lane, y: b.y }, b];
                    if clear_of_cards(input, &placement, &points) {
                        paths = vec![CubicPath {
                            start: a,
                            segments: row_stubs(&points).collect(),
                        }];
                    }
                }
            }
            for (end, row) in rows.into_iter().enumerate() {
                let Some((exact, bounds, east)) = row else {
                    continue;
                };
                if end == 0 {
                    attach_row(
                        paths.first_mut().unwrap(),
                        exact,
                        bounds,
                        east,
                        input.orthogonal(),
                    );
                } else {
                    let path = paths.last_mut().unwrap();
                    let mut backward = reversed(path.clone());
                    attach_row(&mut backward, exact, bounds, east, input.orthogonal());
                    *path = reversed(backward);
                }
            }
            let first = paths.first_mut().expect("validated cubic path");
            if let Some(anchor) = anchor(input, &placement, edge, true, first.start) {
                let segments = endpoint_bridge(input, edge, anchor, first.start, true);
                if input.orthogonal() && segments.is_empty() {
                    let segment = first.segments.first_mut().unwrap();
                    snap_coincident_controls(segment, first.start, anchor);
                }
                first.segments.splice(0..0, segments);
                first.start = anchor;
            }
            let last = paths.last_mut().expect("validated cubic path");
            if let Some(anchor) = anchor(input, &placement, edge, false, last.end()) {
                let segments = endpoint_bridge(input, edge, last.end(), anchor, false);
                if segments.is_empty() {
                    let segment = last.segments.last_mut().unwrap();
                    if input.orthogonal() {
                        snap_coincident_controls(segment, segment.end, anchor);
                    }
                    segment.end = anchor;
                } else {
                    last.segments.extend(segments);
                }
            }
        }
        let mut label_position = |key, size| {
            let origin = edge_frame.label(raw, key, size)?;
            if compound_loop {
                exterior.push(Rect { origin, size });
            }
            Ok::<_, LayoutIssue>(origin)
        };
        let label_key = if input.orthogonal() { "xlp" } else { "lp" };
        let label = edge
            .label
            .as_ref()
            .map(|label| label_position(label_key, label.size))
            .transpose()?;
        if let Some(labels) = input.graph.endpoint_labels.get(&edge.id) {
            let keys = if input.reversed(edge) {
                ["head_lp", "tail_lp"]
            } else {
                ["tail_lp", "head_lp"]
            };
            let mut read = |index: usize| {
                labels[index]
                    .as_ref()
                    .map(|label| label_position(keys[index], label.size))
                    .transpose()
            };
            placement
                .endpoint_labels
                .insert(edge.id, [read(0)?, read(1)?]);
        }
        let route = paths.iter().flat_map(CubicPath::sample).collect();
        placement.edges.insert(edge.id, PlacedEdge { route, label });
        placement.edge_curves.insert(edge.id, paths);
    }

    if input.orthogonal() || input.graph.clear_edge_labels {
        exterior.extend(clear_edge_labels(input, &mut placement));
    }
    fit_exterior(input, &mut placement, exterior);
    input.graph.clear_diamond_labels(&mut placement);
    Ok(LayoutOutput {
        placement,
        warnings,
    })
}

fn clear_of_cards(input: &Input<'_>, placement: &PlacedGraph, points: &[Point]) -> bool {
    placement
        .nodes
        .iter()
        .filter(|(id, _)| !input.is_cluster(**id))
        .all(|(_, node)| {
            points.windows(2).all(|p| {
                let s = segment_bounds((p[0], p[1]));
                right_edge(s) <= node.bounds.origin.x
                    || bottom_edge(s) <= node.bounds.origin.y
                    || s.origin.x >= right_edge(node.bounds)
                    || s.origin.y >= bottom_edge(node.bounds)
            })
        })
}

fn attach_row(path: &mut CubicPath, exact: Point, bounds: Rect, east: bool, orthogonal: bool) {
    let tip = path.start;
    if tip == exact {
        return;
    }
    if !orthogonal {
        // DOT expresses table coordinates in whole points.
        let segment = path.segments.first_mut().unwrap();
        segment.control1 = segment.control1.offset(Point {
            x: exact.x - tip.x,
            y: exact.y - tip.y,
        });
        path.start = exact;
        return;
    }

    // The ortho router may ignore HTML port coordinates. Join its first
    // visible lane after a horizontal departure from the measured row.
    let inside = |point: Point| {
        point.x > bounds.origin.x + 0.05
            && point.x < right_edge(bounds) - 0.05
            && point.y > bounds.origin.y + 0.05
            && point.y < bottom_edge(bounds) - 0.05
    };
    let Some(index) = path
        .segments
        .iter()
        .position(|segment| segment.end != tip && !inside(segment.end))
    else {
        return;
    };
    let next = path.segments[index].end;
    let mut join = Point {
        x: tip.x + (next.x - tip.x) / 3.0,
        y: tip.y + (next.y - tip.y) / 3.0,
    };
    if index != 0 || inside(join) {
        join = next;
    }
    let outside = |x: f64| {
        if east {
            x > exact.x + 0.1
        } else {
            x < exact.x - 0.1
        }
    };
    let lane = if outside(join.x) {
        join.x
    } else {
        exact.x + if east { 8.0 } else { -8.0 }
    };
    let mut points = vec![
        exact,
        Point {
            x: lane,
            y: exact.y,
        },
    ];
    if !outside(join.x) && join.y > bounds.origin.y && join.y < bottom_edge(bounds) {
        let above = bounds.origin.y - 4.0;
        let below = bottom_edge(bounds) + 4.0;
        let y = if join.y - above < below - join.y {
            above
        } else {
            below
        };
        points.extend([Point { x: lane, y }, Point { x: join.x, y }]);
    } else {
        points.push(Point { x: lane, y: join.y });
    }
    points.extend([join, next]);
    path.start = exact;
    path.segments.splice(..=index, row_stubs(&points));
}

fn row_stubs(points: &[Point]) -> impl Iterator<Item = CubicSegment> + '_ {
    points
        .windows(2)
        .filter(|p| p[0] != p[1])
        .map(|p| CubicSegment {
            control1: p[0],
            control2: p[1],
            end: p[1],
        })
}

fn compound_loops(
    input: &Input<'_>,
    placement: &PlacedGraph,
    geometry: Geometry,
) -> Result<Value, LayoutIssue> {
    let loops: Vec<_> = input
        .graph
        .edges
        .iter()
        .filter(|edge| !edge.hidden && input.is_compound_loop(edge))
        .collect();
    if loops.is_empty() {
        return Ok(Value::Null);
    }
    // A cluster cannot serve as both ends of a native dot self-loop. Route
    // these loops on nodes sized from the already placed cluster frames,
    // then translate each node's local geometry back over its cluster.
    let mut dot = format!(
        "digraph Loops {{\ngraph [{}];\nnode [shape=box,label=\"\",fixedsize=true,margin=0];\nedge [dir=none];\n",
        input.routing_attributes(),
    );
    let mut defined = HashSet::new();
    for edge in loops {
        let id = edge.from;
        if defined.insert(id) {
            let size = placement.nodes[&id].bounds.size;
            writeln!(
                dot,
                "n{} [width={},height={}];",
                id.0,
                size.width / 72.0,
                size.height / 72.0
            )
            .unwrap();
        }
        write!(dot, "n{0} -> n{0} [id=e{1}", id.0, edge.id.0).unwrap();
        input.write_edge_labels(&mut dot, edge, input.reversed(edge));
        dot.push_str("];\n");
    }
    dot.push('}');
    geometry(&dot)
}

fn node_labels(node: &MeasuredNode, bounds: Rect) -> Vec<Point> {
    let mut cursor = bounds.origin.offset(Point {
        x: node.label_left_inset,
        y: LABEL_INSET,
    });
    let mut available = bounds.size.width - node.label_left_inset - node.label_right_inset();
    if node.glyph_size().is_some() {
        available = node.label_size().width;
        cursor = Point {
            x: bounds.origin.x + (bounds.size.width - available) / 2.0,
            y: bottom_edge(bounds) + INTERFACE_LABEL_GAP,
        };
    }
    node.labels
        .iter()
        .map(|label| {
            let point = cursor.offset(Point {
                x: node.label_alignment.offset(available, label.size.width),
                y: 0.0,
            });
            cursor.y += label.size.height;
            point
        })
        .collect()
}

fn right_edge(bounds: Rect) -> f64 {
    bounds.origin.x + bounds.size.width
}

fn bottom_edge(bounds: Rect) -> f64 {
    bounds.origin.y + bounds.size.height
}

fn centered(center: Point, size: Size) -> Rect {
    Rect {
        origin: center.offset(Point {
            x: -size.width / 2.0,
            y: -size.height / 2.0,
        }),
        size,
    }
}

fn center(bounds: Rect) -> Point {
    bounds.origin.offset(Point {
        x: bounds.size.width / 2.0,
        y: bounds.size.height / 2.0,
    })
}

fn anchor(
    input: &Input<'_>,
    placement: &PlacedGraph,
    edge: &MeasuredEdge,
    source: bool,
    tip: Point,
) -> Option<Point> {
    let id = if source { edge.from } else { edge.to };
    if let Some(port) = placement.ports.get(&id) {
        return Some(port.anchor);
    }
    let departure = input.departure(edge, source);
    if input.below_caption(id, departure) {
        return None;
    }
    let node = input.nodes[&id];
    if !input.is_cluster(id) && node.glyph_size().is_none() && input.note_insets(id).is_none() {
        return None;
    }
    let bounds = placement.nodes[&id].bounds;
    if input.orthogonal() {
        if let Some(anchor) = node.actor_glyph_anchor(bounds, departure) {
            return Some(anchor);
        }
    }
    let x = tip.x.clamp(bounds.origin.x, right_edge(bounds));
    let y = tip.y.clamp(bounds.origin.y, bottom_edge(bounds));
    let boundary = [
        Point {
            x,
            y: bounds.origin.y,
        },
        Point {
            x: right_edge(bounds),
            y,
        },
        Point {
            x,
            y: bottom_edge(bounds),
        },
        Point {
            x: bounds.origin.x,
            y,
        },
    ];
    let mut anchor = boundary.into_iter().min_by(|a, b| {
        let distance = |p: &Point| (p.x - tip.x).hypot(p.y - tip.y);
        distance(a).total_cmp(&distance(b))
    })?;
    if let Some(diameter) = node.interface_diameter {
        let c = center(bounds);
        let dx = anchor.x - c.x;
        let dy = anchor.y - c.y;
        let scale = diameter / (2.0 * dx.hypot(dy));
        anchor = c.offset(Point {
            x: dx * scale,
            y: dy * scale,
        });
    }
    Some(anchor)
}

fn check_direction(
    placement: &PlacedGraph,
    edge: &MeasuredEdge,
    warnings: &mut Vec<LayoutIssue>,
) -> Result<(), LayoutIssue> {
    let Some(hint) = &edge.direction else {
        return Ok(());
    };
    let point = |id| {
        placement
            .ports
            .get(&id)
            .map_or_else(|| center(placement.nodes[&id].bounds), |port| port.anchor)
    };
    let from = point(edge.from);
    let to = point(edge.to);
    let ordered = match hint.value {
        Direction::Left => to.x < from.x,
        Direction::Right => to.x > from.x,
        Direction::Up => to.y < from.y,
        Direction::Down => to.y > from.y,
    };
    if !ordered {
        let issue = LayoutIssue::new("Graphviz could not satisfy the directional constraint")
            .at(&hint.origin);
        if hint.strength == Strength::Required {
            return Err(issue);
        }
        warnings.push(issue);
    }
    Ok(())
}

// Keep the corrections from Dot's measured envelopes and proxy ports
// to the actual attachment points rectilinear in ortho mode.
fn endpoint_bridge(
    input: &Input<'_>,
    edge: &MeasuredEdge,
    start: Point,
    end: Point,
    source: bool,
) -> Vec<CubicSegment> {
    if !input.orthogonal() || (start.x == end.x || start.y == end.y) {
        return bridge(start, end).into_iter().collect();
    }
    let id = if source { edge.from } else { edge.to };
    let horizontal = input.ports.get(&id).map_or_else(
        || {
            input.nodes[&id].caption_anchor
                && matches!(
                    input.departure(edge, source),
                    Direction::Left | Direction::Right
                )
        },
        |port| matches!(port.side.value, Side::East | Side::West),
    );
    let bend = if horizontal == source {
        Point {
            x: end.x,
            y: start.y,
        }
    } else {
        Point {
            x: start.x,
            y: end.y,
        }
    };
    [bridge(start, bend), bridge(bend, end)]
        .into_iter()
        .flatten()
        .collect()
}

// A rounded port or glyph anchor can move the tip by a fraction of a
// pixel. Keep coincident control points at the tip so this does not create
// a spurious backtracking tangent for the connector decoration.
fn snap_coincident_controls(segment: &mut CubicSegment, tip: Point, anchor: Point) {
    for control in [&mut segment.control1, &mut segment.control2] {
        if *control == tip {
            *control = anchor;
        }
    }
}

fn bridge(start: Point, end: Point) -> Option<CubicSegment> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let along = |t| {
        start.offset(Point {
            x: dx * t,
            y: dy * t,
        })
    };
    ((dx.abs() > 0.1) || (dy.abs() > 0.1)).then(|| CubicSegment {
        control1: along(1.0 / 3.0),
        control2: along(2.0 / 3.0),
        end,
    })
}

fn reversed(path: CubicPath) -> CubicPath {
    let start = path.end();
    let previous =
        std::iter::once(path.start).chain(path.segments.iter().map(|segment| segment.end));
    let segments: Vec<_> = path
        .segments
        .iter()
        .zip(previous)
        .map(|(segment, end)| CubicSegment {
            control1: segment.control2,
            control2: segment.control1,
            end,
        })
        .collect();
    CubicPath {
        start,
        segments: segments.into_iter().rev().collect(),
    }
}

// Dot can center a same-rank label on its own spline. Exterior labels on
// orthogonal routes can collide after endpoint projection.
fn clear_edge_labels(input: &Input<'_>, placement: &mut PlacedGraph) -> Vec<Rect> {
    let labels: Vec<_> = input
        .graph
        .edges
        .iter()
        .filter_map(|edge| {
            let size = edge.label.as_ref()?.size;
            let origin = placement.edges.get(&edge.id)?.label?;
            Some((edge.id, Rect { origin, size }))
        })
        .collect();
    if labels.is_empty() {
        return Vec::new();
    }

    let mut occupied = Vec::new();
    for node in &input.graph.nodes {
        let geometry = &placement.nodes[&node.id];
        let bounds = geometry.bounds;
        if input.is_cluster(node.id) {
            let nw = bounds.origin;
            let ne = Point {
                x: right_edge(bounds),
                y: nw.y,
            };
            let sw = Point {
                x: nw.x,
                y: bottom_edge(bounds),
            };
            let se = Point { x: ne.x, y: sw.y };
            occupied.extend([(nw, ne), (ne, se), (se, sw), (sw, nw)].map(segment_bounds));
            if input.graph.clear_edge_labels {
                occupied.push(Rect {
                    origin: bounds.origin,
                    size: Size {
                        width: bounds.size.width,
                        height: (node.header_height() + 2.0 * LABEL_INSET).min(bounds.size.height),
                    },
                });
            }
        } else {
            occupied.push(bounds);
        }
        occupied.extend(
            geometry
                .labels
                .iter()
                .zip(&node.labels)
                .map(|(&origin, label)| Rect {
                    origin,
                    size: label.size,
                }),
        );
    }
    for port in &input.graph.ports {
        let geometry = &placement.ports[&port.id];
        occupied.extend([
            geometry.bounds,
            Rect {
                origin: geometry.label,
                size: port.label.size,
            },
        ]);
    }
    for (id, positions) in &placement.endpoint_labels {
        for (origin, label) in positions.iter().zip(&input.graph.endpoint_labels[id]) {
            if let (Some(origin), Some(label)) = (origin, label) {
                occupied.push(Rect {
                    origin: *origin,
                    size: label.size,
                });
            }
        }
    }
    for path in placement.edge_curves.values().flatten() {
        if input.orthogonal() {
            let points = path.segments.iter().map(|segment| segment.end);
            occupied.extend(
                std::iter::once(path.start)
                    .chain(points.clone())
                    .zip(points)
                    .map(segment_bounds),
            );
        } else {
            occupied.extend(
                path.sample()
                    .windows(2)
                    .map(|p| segment_bounds((p[0], p[1]))),
            );
        }
    }

    let mut labels = labels;
    for index in 0..labels.len() {
        let (id, mut bounds) = labels[index];
        let clear = |origin: Point| {
            let label = Rect { origin, ..bounds };
            occupied
                .iter()
                .copied()
                .chain(
                    labels
                        .iter()
                        .enumerate()
                        .filter(|(other, _)| *other != index)
                        .map(|(_, (_, bounds))| *bounds),
                )
                .all(|obstacle| {
                    const GAP: f64 = 2.0;
                    right_edge(label) + GAP <= obstacle.origin.x
                        || bottom_edge(label) + GAP <= obstacle.origin.y
                        || right_edge(obstacle) + GAP <= label.origin.x
                        || bottom_edge(obstacle) + GAP <= label.origin.y
                })
        };
        // Keep Dot's label association and place it in the closest clear
        // position within a small neighborhood.
        let origin = bounds.origin;
        let radius_limit = (bounds.size.width.max(bounds.size.height) + 8.0).clamp(48.0, 160.0);
        let mut candidates = (0_i32..=(radius_limit / 4.0).ceil() as i32)
            .flat_map(|radius| {
                (-radius..=radius).flat_map(move |dx| {
                    let dy = radius - dx.abs();
                    [dy, -dy].map(|dy| {
                        origin.offset(Point {
                            x: f64::from(dx) * 4.0,
                            y: f64::from(dy) * 4.0,
                        })
                    })
                })
            })
            .filter(|&origin| clear(origin));
        let mut candidate = candidates.next();
        if let (true, Some(first), Some(paths)) = (
            input.orthogonal(),
            candidate.filter(|&first| first != origin),
            placement.edge_curves.get(&id),
        ) {
            // Moving away from an obstruction can detach an xlabel from its
            // own shaft. Favor a closer part of that shaft when the ordinary
            // clearance move leaves more than one label height between them.
            let segments: Vec<_> = paths
                .iter()
                .flat_map(|path| {
                    let ends = path.segments.iter().map(|segment| segment.end);
                    std::iter::once(path.start).chain(ends.clone()).zip(ends)
                })
                .map(segment_bounds)
                .collect();
            let distance = |origin: Point| {
                let label = Rect { origin, ..bounds };
                segments.iter().fold(f64::INFINITY, |distance, &segment| {
                    let dx = (label.origin.x - right_edge(segment))
                        .max(segment.origin.x - right_edge(label))
                        .max(0.0);
                    let dy = (label.origin.y - bottom_edge(segment))
                        .max(segment.origin.y - bottom_edge(label))
                        .max(0.0);
                    distance.min(dx + dy)
                })
            };
            let first_distance = distance(first);
            if first_distance > bounds.size.height {
                let mut best = first_distance;
                for origin in candidates {
                    let gap = distance(origin);
                    if gap < best {
                        candidate = Some(origin);
                        best = gap;
                        if gap <= bounds.size.height {
                            break;
                        }
                    }
                }
            }
        }
        if let Some(origin) = candidate {
            bounds.origin = origin;
            labels[index].1 = bounds;
            placement.edges.get_mut(&id).unwrap().label = Some(origin);
        }
    }
    labels.into_iter().map(|(_, bounds)| bounds).collect()
}

fn segment_bounds((a, b): (Point, Point)) -> Rect {
    Rect {
        origin: Point {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
        },
        size: Size {
            width: (a.x - b.x).abs(),
            height: (a.y - b.y).abs(),
        },
    }
}

fn fit_exterior(input: &Input<'_>, placement: &mut PlacedGraph, exterior: Vec<Rect>) {
    let ports = input.graph.ports.iter().flat_map(|measured| {
        let port = &placement.ports[&measured.id];
        [
            port.bounds,
            Rect {
                origin: port.label,
                size: measured.label.size,
            },
        ]
    });
    let mut left: f64 = 0.0;
    let mut top: f64 = 0.0;
    for bounds in ports.chain(exterior) {
        left = left.min(bounds.origin.x - PAD);
        top = top.min(bounds.origin.y - PAD);
        placement.size.width = placement.size.width.max(right_edge(bounds) + PAD);
        placement.size.height = placement.size.height.max(bottom_edge(bounds) + PAD);
    }
    placement.include_bounds(Rect {
        origin: Point { x: left, y: top },
        size: Size::default(),
    });
}

#[derive(Clone, Copy)]
struct Frame {
    left: f64,
    top: f64,
}

impl Frame {
    fn point(&self, x: f64, y: f64) -> Point {
        Point {
            x: x - self.left + PAD,
            y: self.top - y + PAD,
        }
    }

    fn position(&self, value: &Value) -> Result<Point, LayoutIssue> {
        let [x, y] = numbers(value)?;
        Ok(self.point(x, y))
    }

    fn rect(&self, value: &Value) -> Result<Rect, LayoutIssue> {
        let [left, bottom, right, top] = numbers(value)?;
        Ok(Rect {
            origin: self.point(left, top),
            size: Size {
                width: right - left,
                height: top - bottom,
            },
        })
    }

    fn label(&self, value: &Value, key: &str, size: Size) -> Result<Point, LayoutIssue> {
        Ok(centered(self.position(&value[key])?, size).origin)
    }

    fn curves(&self, edge: &Value) -> Result<Vec<CubicPath>, LayoutIssue> {
        let mut paths = Vec::new();
        for op in edge["_draw_"].as_array().into_iter().flatten() {
            if !matches!(op["op"].as_str(), Some("b" | "B")) {
                continue;
            }
            let points = op["points"].as_array().ok_or_else(invalid)?;
            let (start, rest) = points.split_first().ok_or_else(invalid)?;
            let point = |p: &Value| -> Result<Point, LayoutIssue> {
                let x = number(&p[0])?;
                let y = number(&p[1])?;
                Ok(self.point(x, y))
            };
            let mut segments = Vec::new();
            let mut chunks = rest.chunks_exact(3);
            for chunk in &mut chunks {
                segments.push(CubicSegment {
                    control1: point(&chunk[0])?,
                    control2: point(&chunk[1])?,
                    end: point(&chunk[2])?,
                });
            }
            if segments.is_empty() || !chunks.remainder().is_empty() {
                return Err(invalid());
            }
            paths.push(CubicPath {
                start: point(start)?,
                segments,
            });
        }
        if paths.is_empty() {
            return Err(LayoutIssue::new(format!(
                "Graphviz omitted the cubic route for {}",
                edge["id"]
            )));
        }
        Ok(paths)
    }
}

fn indexed<'a>(array: &'a Value, key: &str) -> HashMap<&'a str, &'a Value> {
    array
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| Some((value[key].as_str()?, value)))
        .collect()
}

fn lookup<'a>(values: &HashMap<&str, &'a Value>, id: &str) -> Result<&'a Value, LayoutIssue> {
    values
        .get(id)
        .copied()
        .ok_or_else(|| LayoutIssue::new(format!("Graphviz omitted occurrence {id}")))
}

fn invalid() -> LayoutIssue {
    LayoutIssue::new("Graphviz returned invalid numeric geometry")
}

fn number(value: &Value) -> Result<f64, LayoutIssue> {
    value
        .as_f64()
        .or_else(|| value.as_str()?.parse().ok())
        .filter(|value| value.is_finite())
        .ok_or_else(invalid)
}

fn numbers<const N: usize>(value: &Value) -> Result<[f64; N], LayoutIssue> {
    let mut tokens = value.as_str().ok_or_else(invalid)?.split(',');
    let mut values = [0.0; N];
    for slot in &mut values {
        *slot = tokens
            .next()
            .and_then(|part| part.parse::<f64>().ok())
            .filter(|value| value.is_finite())
            .ok_or_else(invalid)?;
    }
    if tokens.next().is_some() {
        return Err(invalid());
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn graphviz_draw_operations_keep_subpath_boundaries_and_controls() {
        let frame = Frame {
            left: 10.0,
            top: 80.0,
        };
        let paths = frame
            .curves(&json!({
                "id": "e7",
                "_draw_": [
                    {"op": "c", "color": "#000000"},
                    {"op": "b", "points": [[12, 72], [16, 65], [20, 70], [22, 65]]},
                    {"op": "b", "points": [[30, 60], [36, 58], [39, 53], [43, 56]]}
                ]
            }))
            .unwrap();

        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].start, Point { x: 14.0, y: 20.0 });
        assert_ne!(paths[0].end(), paths[1].start);
        assert_eq!(paths[1].segments[0].control2, Point { x: 41.0, y: 39.0 });

        let backwards = reversed(paths[1].clone());
        assert_eq!(backwards.start, paths[1].end());
        assert_eq!(backwards.end(), paths[1].start);
        assert_eq!(
            backwards.segments[0].control1,
            paths[1].segments[0].control2
        );
        assert_eq!(
            backwards.segments[0].control2,
            paths[1].segments[0].control1
        );
    }
}
