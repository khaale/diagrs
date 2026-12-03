use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
};

use diagrs_graphics::{LayoutIssue, LayoutOutput, OccurrenceId as Id, Point, Rect, Size, Strength};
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
            node.glyph_size()
                .map(|glyph| Rect {
                    origin: envelope.origin.offset(Point {
                        x: (size.width - glyph.width) / 2.0,
                        y: 0.0,
                    }),
                    size: glyph,
                })
                .unwrap_or(envelope)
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
            let first = paths.first_mut().expect("validated cubic path");
            if let Some(anchor) = anchor(input, &placement, edge.from, first.start) {
                if let Some(bridge) = bridge(anchor, first.start) {
                    first.segments.insert(0, bridge);
                }
                first.start = anchor;
            }
            let last = paths.last_mut().expect("validated cubic path");
            if let Some(anchor) = anchor(input, &placement, edge.to, last.end()) {
                if let Some(bridge) = bridge(last.end(), anchor) {
                    last.segments.push(bridge);
                } else if let Some(segment) = last.segments.last_mut() {
                    segment.end = anchor;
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
        let label = edge
            .label
            .as_ref()
            .map(|label| label_position("lp", label.size))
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

    fit_exterior(input, &mut placement, exterior);
    Ok(LayoutOutput {
        placement,
        warnings,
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
    let mut dot = String::from(
        "digraph Loops {\nnode [shape=box,label=\"\",fixedsize=true,margin=0];\nedge [dir=none];\n",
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

fn anchor(input: &Input<'_>, placement: &PlacedGraph, id: Id, tip: Point) -> Option<Point> {
    if let Some(port) = placement.ports.get(&id) {
        return Some(port.anchor);
    }
    let node = input.nodes[&id];
    if !input.is_cluster(id) && node.glyph_size().is_none() {
        return None;
    }
    let bounds = placement.nodes[&id].bounds;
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
    if left == 0.0 && top == 0.0 {
        return;
    }
    let offset = Point { x: -left, y: -top };
    let shift = |point: &mut Point| *point = point.offset(offset);
    for node in placement.nodes.values_mut() {
        shift(&mut node.bounds.origin);
        node.labels.iter_mut().for_each(shift);
    }
    for port in placement.ports.values_mut() {
        shift(&mut port.bounds.origin);
        shift(&mut port.anchor);
        shift(&mut port.label);
    }
    for edge in placement.edges.values_mut() {
        edge.route
            .iter_mut()
            .chain(edge.label.iter_mut())
            .for_each(shift);
    }
    for labels in placement.endpoint_labels.values_mut() {
        labels.iter_mut().flatten().for_each(shift);
    }
    for path in placement.edge_curves.values_mut().flatten() {
        shift(&mut path.start);
        for segment in &mut path.segments {
            shift(&mut segment.control1);
            shift(&mut segment.control2);
            shift(&mut segment.end);
        }
    }
    placement.size.width += offset.x;
    placement.size.height += offset.y;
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
