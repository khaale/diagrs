use std::collections::{BTreeMap, BTreeSet};

use d2_rs_tala as tala;
use diagrs::{
    graphics::{OccurrenceId as Id, Point, Rect, Size, Strength},
    structural::{
        Direction,
        presentation::{
            INTERFACE_LABEL_GAP, LABEL_INSET, MeasuredGraph, PlacedEdge, PlacedGraph, PlacedNode,
        },
    },
};

pub const SEED: i64 = 1;

pub struct Input {
    graph: tala::Graph,
    nodes: BTreeMap<Id, tala::NodeId>,
    edges: BTreeMap<Id, tala::EdgeId>,
}

pub struct Result {
    pub placement: PlacedGraph,
    pub warnings: Vec<String>,
    pub frozen_max_delta: Option<f64>,
}

// Retain ELK notes and label bands in their original root frame. Only rendering
// may translate the canvas if a route extends above or left of that frame.
impl Input {
    pub fn new(measured: &MeasuredGraph, frozen: Option<&PlacedGraph>) -> ResultOf<Self> {
        for edge in measured.edges.iter().filter(|edge| !edge.hidden) {
            if let Some(port) = measured
                .ports
                .iter()
                .find(|port| port.id == edge.from || port.id == edge.to)
            {
                return Err(format!(
                    "unsupported exact port anchor {} on edge {}",
                    port.id.0, edge.id.0
                ));
            }
            if measured.row_anchors.contains_key(&edge.id) {
                return Err(format!(
                    "unsupported exact row anchor on edge {}",
                    edge.id.0
                ));
            }
            if edge
                .direction
                .as_ref()
                .is_some_and(|hint| hint.strength == Strength::Required)
            {
                return Err(format!("unsupported required side on edge {}", edge.id.0));
            }
        }
        if frozen.is_none() && !measured.ports.is_empty() {
            return Err("unsupported placement of authored ports".into());
        }

        let parents: BTreeSet<_> = measured
            .nodes
            .iter()
            .filter_map(|node| node.parent)
            .collect();
        let direction = measured
            .orientation
            .as_ref()
            .map(|hint| hint.value)
            .or(measured.default_direction)
            .unwrap_or(Direction::Down);
        let direction = match direction {
            Direction::Up => tala::Direction::Up,
            Direction::Down => tala::Direction::Down,
            Direction::Left => tala::Direction::Left,
            Direction::Right => tala::Direction::Right,
        };
        let mut graph = tala::Graph::with_direction(direction);
        let mut nodes = BTreeMap::new();
        for node in &measured.nodes {
            let size = match frozen {
                Some(placement) => match placement.nodes.get(&node.id) {
                    Some(placed) => placed.bounds.size,
                    None => return Err(format!("ELK omitted node {}", node.id.0)),
                },
                None => node.glyph_size().unwrap_or(node.size),
            };
            let mut input = tala::Node::new(format!("occurrence-{}", node.id.0), to_size(size));
            let label = node.label_size();
            if node.interface_diameter.is_some() {
                input.shape = tala::ShapeKind::Circle;
            }
            if node.glyph_size().is_some() && label.height > 0.0 {
                input.external_label = Some(tala::ExternalLabel {
                    size: tala::Size {
                        width: node.external_label_width(),
                        height: label.height,
                    },
                    side: tala::ExternalSide::Bottom,
                    alignment: tala::ExternalAlignment::Center,
                    automatic: false,
                    reserve_space: true,
                });
            }
            if parents.contains(&node.id) {
                input.content_insets.top = node.header_height() + 2.0 * LABEL_INSET;
            } else {
                input.fixed_width = true;
                input.fixed_height = true;
            }
            let id = graph.add_node(input);
            if let Some(placement) = frozen {
                graph.set_initial_position(
                    id,
                    Some(to_point(placement.nodes[&node.id].bounds.origin)),
                );
            }
            nodes.insert(node.id, id);
        }
        for node in &measured.nodes {
            graph.node_mut(nodes[&node.id]).unwrap().parent = node.parent.map(|id| nodes[&id]);
        }

        let mut edges = BTreeMap::new();
        for edge in measured.edges.iter().filter(|edge| !edge.hidden) {
            let (Some(&source), Some(&target)) = (nodes.get(&edge.from), nodes.get(&edge.to))
            else {
                return Err(format!("unsupported endpoint on edge {}", edge.id.0));
            };
            let id = graph.add_edge(tala::Edge { source, target });
            if let Some(label) = &edge.label {
                graph.set_edge_label(
                    id,
                    Some(tala::EdgeLabel {
                        text: format!("occurrence-{}", edge.id.0),
                        size: to_size(label.size),
                        position: tala::LabelPosition::Unset,
                        percentage: 0.5,
                    }),
                );
            }
            if let Some(placed) = frozen.and_then(|base| base.edges.get(&edge.id)) {
                graph.set_edge_route(id, placed.route.iter().copied().map(to_point).collect());
            }
            edges.insert(edge.id, id);
        }
        Ok(Self {
            graph,
            nodes,
            edges,
        })
    }

    pub fn place(
        &self,
        measured: &MeasuredGraph,
        frozen: Option<&PlacedGraph>,
    ) -> ResultOf<Result> {
        let options = tala::LayoutOptions {
            seeds: vec![SEED],
            max_concurrency: 1,
        };
        let output = match frozen {
            Some(_) => tala::Engine.route_edges(&self.graph, &options),
            None => tala::Engine.layout(&self.graph, &options),
        }
        .map_err(|error| error.to_string())?;
        if output.boxes.len() != self.nodes.len() || output.routes.len() != self.edges.len() {
            return Err(format!(
                "TALA changed inventory: {} of {} nodes, {} of {} visible routes",
                output.boxes.len(),
                self.nodes.len(),
                output.routes.len(),
                self.edges.len()
            ));
        }

        let mut placement = frozen.cloned().unwrap_or_default();
        let mut max_delta: f64 = 0.0;
        for node in &measured.nodes {
            let bounds = output
                .boxes
                .get(&self.nodes[&node.id])
                .ok_or_else(|| format!("TALA omitted occurrence {}", node.id.0))?;
            let bounds = Rect {
                origin: from_point(bounds.origin),
                size: from_size(bounds.size),
            };
            if ![
                bounds.origin.x,
                bounds.origin.y,
                bounds.size.width,
                bounds.size.height,
            ]
            .iter()
            .all(|n| n.is_finite())
            {
                return Err(format!("nonfinite bounds for occurrence {}", node.id.0));
            }
            if let Some(base) = frozen {
                let reference = base.nodes[&node.id].bounds;
                for (a, b) in [
                    (bounds.origin.x, reference.origin.x),
                    (bounds.origin.y, reference.origin.y),
                    (bounds.size.width, reference.size.width),
                    (bounds.size.height, reference.size.height),
                ] {
                    max_delta = max_delta.max((a - b).abs());
                }
            } else {
                let external = node.glyph_size().is_some();
                let label_size = node.label_size();
                let available = if external {
                    label_size.width
                } else {
                    bounds.size.width - node.label_left_inset - node.label_right_inset()
                };
                let (x, mut y) = if external {
                    (
                        bounds.origin.x + (bounds.size.width - label_size.width) / 2.0,
                        bounds.origin.y + bounds.size.height + INTERFACE_LABEL_GAP,
                    )
                } else {
                    (
                        bounds.origin.x + node.label_left_inset,
                        bounds.origin.y + LABEL_INSET,
                    )
                };
                let labels = node
                    .labels
                    .iter()
                    .map(|label| {
                        let origin = Point {
                            x: x + node.label_alignment.offset(available, label.size.width),
                            y,
                        };
                        y += label.size.height;
                        origin
                    })
                    .collect();
                placement
                    .nodes
                    .insert(node.id, PlacedNode { bounds, labels });
            }
        }
        if max_delta != 0.0 {
            return Err(format!("TALA changed fixed ELK bounds by {max_delta} px"));
        }

        for edge in measured.edges.iter().filter(|edge| !edge.hidden) {
            let id = self.edges[&edge.id];
            let points = output
                .routes
                .get(&id)
                .ok_or_else(|| format!("TALA omitted route {}", edge.id.0))?;
            let mut points = points.clone();
            points.dedup();
            if points.len() < 2 || !points.iter().copied().map(from_point).all(finite) {
                return Err(format!("TALA returned invalid route {}", edge.id.0));
            }
            let label = if edge.label.is_some() {
                let label = output
                    .edge_labels
                    .get(&id)
                    .ok_or_else(|| format!("TALA omitted label {}", edge.id.0))?;
                let position = match label.position {
                    tala::LabelPosition::Unset => tala::LabelPosition::InsideMiddleCenter,
                    position => position,
                };
                let width = measured
                    .edge_shaft_extents
                    .get(&edge.id)
                    .map_or(2.0, |w| w * 2.0);
                let top_left = tala::route_label::top_left(
                    &points,
                    position,
                    width,
                    label.percentage,
                    label.size,
                )
                .map(from_point)
                .filter(|point| finite(*point))
                .ok_or_else(|| format!("TALA returned invalid label {}", edge.id.0))?;
                Some(top_left)
            } else {
                None
            };
            placement.edges.insert(
                edge.id,
                PlacedEdge {
                    route: points.into_iter().map(from_point).collect(),
                    label,
                },
            );
            placement.edge_curves.remove(&edge.id);
        }

        let mut warnings = output.report.warnings;
        for (count, message) in [
            (
                measured.edges.iter().filter(|edge| edge.hidden).count(),
                "hidden edges omitted from TALA input",
            ),
            (
                measured
                    .edges
                    .iter()
                    .filter(|edge| !edge.hidden && edge.direction.is_some())
                    .count(),
                "per-edge direction preferences unmodeled",
            ),
            (
                measured
                    .edges
                    .iter()
                    .filter(|edge| edge.no_rank || edge.track.is_some())
                    .count(),
                "norank or track hints unmodeled",
            ),
            (
                measured.compound_terminals.len(),
                "compound terminal preferences unmodeled",
            ),
            (
                measured.endpoint_labels.len(),
                "endpoint label clearances left to the presenter or prior ELK placement",
            ),
        ] {
            if count > 0 {
                warnings.push(format!("{count} {message}"));
            }
        }
        if frozen.is_none() && !measured.placement_links.is_empty() {
            warnings.push(format!(
                "{} placement links unmodeled",
                measured.placement_links.len()
            ));
        }
        if !measured.notes.is_empty() || !measured.relation_notes.is_empty() {
            warnings.push(if frozen.is_some() {
                "notes use retained ELK geometry or the shared presenter; TALA ignores them as obstacles"
            } else {
                "notes use shared presenter placement; TALA ignores them as obstacles"
            }.into());
        }
        Ok(Result {
            placement,
            warnings,
            frozen_max_delta: frozen.map(|_| max_delta),
        })
    }
}

type ResultOf<T> = std::result::Result<T, String>;

fn finite(point: Point) -> bool {
    point.x.is_finite() && point.y.is_finite()
}

fn to_size(size: Size) -> tala::Size {
    tala::Size {
        width: size.width,
        height: size.height,
    }
}

fn from_size(size: tala::Size) -> Size {
    Size {
        width: size.width,
        height: size.height,
    }
}

fn to_point(point: Point) -> tala::Point {
    tala::Point {
        x: point.x,
        y: point.y,
    }
}

fn from_point(point: tala::Point) -> Point {
    Point {
        x: point.x,
        y: point.y,
    }
}
