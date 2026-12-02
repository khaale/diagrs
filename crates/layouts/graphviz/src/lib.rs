//! Conventional structural placement using Graphviz dot.

#![cfg(any(
    feature = "rust",
    all(feature = "native", any(target_os = "macos", target_os = "linux"))
))]

mod geometry;
#[cfg(all(feature = "native", any(target_os = "macos", target_os = "linux")))]
mod native;

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use diagrs_graphics::{
    LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, OccurrenceId as Id,
    Size,
};
use diagrs_structural::{
    presentation::{
        MeasuredEdge, MeasuredGraph, MeasuredNode, MeasuredPort, PlacedGraph, INTERFACE_LABEL_GAP,
        LABEL_INSET,
    },
    Direction,
};
use serde_json::Value;

type Geometry = fn(&str) -> Result<Value, LayoutIssue>;

/// Uses Graphviz's dot engine and the plugin set from the host installation.
#[cfg(all(feature = "native", any(target_os = "macos", target_os = "linux")))]
#[derive(Default)]
pub struct Graphviz;

/// Uses the portable Rust port of Graphviz dot.
#[cfg(feature = "rust")]
#[derive(Default)]
pub struct RustGraphviz;

#[cfg(feature = "rust")]
fn rust_geometry(dot: &str) -> Result<Value, LayoutIssue> {
    let json = graphviz_pure::render_dot(dot, "dot", "json")
        .map_err(|error| LayoutIssue::new(format!("Rust Graphviz layout failed: {error}")))?
        .into_output();
    serde_json::from_str(&json)
        .map_err(|error| LayoutIssue::new(format!("Invalid Rust Graphviz JSON geometry: {error}")))
}

macro_rules! dot_engine {
    ($engine:ty, $geometry:path) => {
        impl LayoutEngine<MeasuredGraph, PlacedGraph> for $engine {
            fn capabilities(&self) -> LayoutCapabilities {
                LayoutCapabilities {
                    rank_spacing: true,
                    node_spacing: true,
                }
            }

            fn place(
                &self,
                measured: &MeasuredGraph,
                options: LayoutOptions,
            ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
                options.validate(self.capabilities())?;
                let input = Input::new(measured)?;
                let data = $geometry(&input.dot(options))?;
                geometry::place(&input, &data, $geometry)
            }
        }
    };
}

#[cfg(all(feature = "native", any(target_os = "macos", target_os = "linux")))]
dot_engine!(Graphviz, native::geometry);
#[cfg(feature = "rust")]
dot_engine!(RustGraphviz, rust_geometry);

struct Input<'a> {
    graph: &'a MeasuredGraph,
    direction: Direction,
    children: HashMap<Option<Id>, Vec<&'a MeasuredNode>>,
    ports: HashMap<Id, &'a MeasuredPort>,
    owner_ports: HashMap<Id, Vec<&'a MeasuredPort>>,
    nodes: HashMap<Id, &'a MeasuredNode>,
    connected: HashSet<Id>,
}

impl<'a> Input<'a> {
    fn new(graph: &'a MeasuredGraph) -> Result<Self, LayoutIssue> {
        // A relative hint can establish the rank axis. Its sign orders that
        // pair; it does not reverse the entire graph.
        let direction = graph
            .orientation
            .as_ref()
            .map(|hint| hint.value)
            .or_else(|| {
                graph.edges.iter().find_map(|edge| {
                    edge.direction.as_ref().map(|hint| match hint.value {
                        Direction::Left | Direction::Right => Direction::Right,
                        Direction::Up | Direction::Down => Direction::Down,
                    })
                })
            })
            .or(graph.default_direction)
            .unwrap_or(Direction::Right);
        let nodes: HashMap<_, _> = graph.nodes.iter().map(|node| (node.id, node)).collect();
        let ports: HashMap<_, _> = graph.ports.iter().map(|port| (port.id, port)).collect();
        if nodes.len() != graph.nodes.len() || ports.len() != graph.ports.len() {
            return Err(LayoutIssue::new(
                "Duplicate structural occurrence for Graphviz",
            ));
        }
        let mut children: HashMap<_, Vec<_>> = HashMap::new();
        for node in &graph.nodes {
            children.entry(node.parent).or_default().push(node);
        }
        // Every node must be reached exactly once from the root. Cycles and
        // missing parents would otherwise silently drop their subtrees.
        let mut pending = vec![None];
        let mut visited = 0;
        while let Some(parent) = pending.pop() {
            for node in children.get(&parent).into_iter().flatten() {
                visited += 1;
                pending.push(Some(node.id));
            }
        }
        if visited != nodes.len() {
            return Err(LayoutIssue::new(
                "Invalid structural containment for Graphviz",
            ));
        }
        let mut owner_ports: HashMap<_, Vec<_>> = HashMap::new();
        for port in &graph.ports {
            if !nodes.contains_key(&port.owner) || nodes.contains_key(&port.id) {
                return Err(LayoutIssue::new(
                    "Invalid structural port occurrence for Graphviz",
                ));
            }
            owner_ports.entry(port.owner).or_default().push(port);
        }
        let connected: HashSet<_> = graph
            .edges
            .iter()
            .filter(|edge| {
                edge.from != edge.to
                    || !(children.contains_key(&Some(edge.from))
                        || owner_ports.contains_key(&edge.from))
            })
            .flat_map(|edge| [edge.from, edge.to])
            .collect();
        if connected
            .iter()
            .any(|id| !nodes.contains_key(id) && !ports.contains_key(id))
        {
            return Err(LayoutIssue::new(
                "Missing structural edge endpoint for Graphviz",
            ));
        }
        Ok(Self {
            graph,
            direction,
            children,
            ports,
            owner_ports,
            nodes,
            connected,
        })
    }

    fn is_cluster(&self, id: Id) -> bool {
        self.children.contains_key(&Some(id)) || self.owner_ports.contains_key(&id)
    }

    fn is_compound_loop(&self, edge: &MeasuredEdge) -> bool {
        edge.from == edge.to && self.is_cluster(edge.from)
    }

    fn dot(&self, options: LayoutOptions) -> String {
        let rankdir = match self.direction {
            Direction::Right => "LR",
            Direction::Left => "RL",
            Direction::Down => "TB",
            Direction::Up => "BT",
        };
        let mut dot = format!(
            "digraph G {{\ngraph [rankdir={rankdir}, compound=true, splines=spline, nodesep={}, ranksep={}];\n\
             node [shape=box, label=\"\", fixedsize=true, margin=0];\nedge [dir=none];\n",
            options.node_spacing.unwrap_or(26.0) / 72.0,
            options.rank_spacing.unwrap_or(42.0) / 72.0,
        );
        self.write_children(&mut dot, None);
        for edge in &self.graph.edges {
            if !self.is_compound_loop(edge) {
                self.write_edge(&mut dot, edge);
            }
        }
        dot.push_str("}\n");
        dot
    }

    fn write_children(&self, dot: &mut String, parent: Option<Id>) {
        for node in self.children.get(&parent).into_iter().flatten() {
            let id = node.id.0;
            if self.is_cluster(node.id) {
                let ports = self
                    .owner_ports
                    .get(&node.id)
                    .map_or(&[][..], Vec::as_slice);
                let label = blank_label(Size {
                    width: node.size.width.max(20.0),
                    height: (node.header_height() + LABEL_INSET).max(1.0),
                });
                // dot flips its cluster label position with bottom-to-top ranks.
                let labelloc = if self.direction == Direction::Up {
                    "b"
                } else {
                    "t"
                };
                writeln!(
                    dot,
                    "subgraph cluster_{id} {{\ngraph [label={label}, labelloc={labelloc}, labeljust=l, margin=16];"
                ).unwrap();
                self.write_children(dot, Some(node.id));
                for port in ports {
                    writeln!(dot, "p{} [width=0.02, height=0.02];", port.id.0).unwrap();
                }
                if self.connected.contains(&node.id) {
                    writeln!(dot, "n{id} [width=0.02, height=0.02];").unwrap();
                }
                dot.push_str("}\n");
            } else if let Some(glyph) = node.glyph_size() {
                let label = blank_table(&[
                    cell(glyph, " PORT=\"glyph\""),
                    cell(
                        Size {
                            width: node.external_label_width().max(glyph.width),
                            height: node.label_size().height + INTERFACE_LABEL_GAP,
                        },
                        "",
                    ),
                ]);
                writeln!(dot, "n{id} [shape=plain, fixedsize=false, label={label}];").unwrap();
            } else {
                writeln!(
                    dot,
                    "n{id} [width={},height={}];",
                    node.size.width.max(1.0) / 72.0,
                    node.size.height.max(1.0) / 72.0,
                )
                .unwrap();
            }
        }
    }

    fn reversed(&self, edge: &MeasuredEdge) -> bool {
        edge.direction
            .as_ref()
            .is_some_and(|hint| hint.value == self.direction.reversed())
    }

    fn write_edge(&self, dot: &mut String, edge: &MeasuredEdge) {
        let reverse = self.reversed(edge);
        let [from, to] = if reverse {
            [edge.to, edge.from]
        } else {
            [edge.from, edge.to]
        };
        let id = edge.id.0;
        let tail = self.endpoint(from, true);
        let head = self.endpoint(to, false);
        write!(dot, "{tail} -> {head} [id=e{id}").unwrap();
        if edge.hidden {
            dot.push_str(",style=invis");
        }
        if edge.no_rank {
            dot.push_str(",constraint=false");
        }
        for (side, endpoint, other) in [("ltail", from, to), ("lhead", to, from)] {
            let group = self
                .ports
                .get(&endpoint)
                .map(|port| port.owner)
                .or_else(|| self.is_cluster(endpoint).then_some(endpoint));
            if let Some(group) = group.filter(|&group| !self.inside(other, group)) {
                write!(dot, ",{side}=cluster_{}", group.0).unwrap();
            }
        }
        self.write_edge_labels(dot, edge, reverse);
        dot.push_str("];\n");
    }

    fn write_edge_labels(&self, dot: &mut String, edge: &MeasuredEdge, reverse: bool) {
        if let Some(label) = &edge.label {
            write!(dot, ",label={}", blank_label(label.size)).unwrap();
        }
        if let Some(labels) = self.graph.endpoint_labels.get(&edge.id) {
            for (is_head, label) in [reverse, !reverse].into_iter().zip(labels) {
                if let Some(label) = label {
                    let name = if is_head { "headlabel" } else { "taillabel" };
                    write!(dot, ",{name}={}", blank_label(label.size)).unwrap();
                }
            }
        }
    }

    fn endpoint(&self, id: Id, tail: bool) -> String {
        if self.ports.contains_key(&id) {
            return format!("p{}", id.0);
        }
        if self.nodes[&id].glyph_size().is_some() && !self.is_cluster(id) {
            let compass = match (self.direction, tail) {
                (Direction::Right, true) | (Direction::Left, false) => "e",
                (Direction::Left, true) | (Direction::Right, false) => "w",
                (Direction::Down, false) | (Direction::Up, true) => "n",
                // Leave the bottom of the glyph clear for its external label.
                (Direction::Down, true) | (Direction::Up, false) => "e",
            };
            return format!("n{}:glyph:{compass}", id.0);
        }
        format!("n{}", id.0)
    }

    fn inside(&self, id: Id, cluster: Id) -> bool {
        let mut current = Some(self.ports.get(&id).map_or(id, |port| port.owner));
        while let Some(id) = current {
            if id == cluster {
                return true;
            }
            current = self.nodes[&id].parent;
        }
        false
    }
}

fn blank_label(size: Size) -> String {
    blank_table(&[cell(size, "")])
}

fn blank_table(rows: &[String]) -> String {
    format!(
        "<<TABLE BORDER=\"0\" CELLBORDER=\"0\" CELLPADDING=\"0\" CELLSPACING=\"0\">{}</TABLE>>",
        rows.join(""),
    )
}

fn cell(size: Size, attrs: &str) -> String {
    format!(
        "<TR><TD{attrs} WIDTH=\"{:.0}\" HEIGHT=\"{:.0}\" FIXEDSIZE=\"TRUE\"></TD></TR>",
        size.width.ceil().max(1.0),
        size.height.ceil().max(1.0),
    )
}
