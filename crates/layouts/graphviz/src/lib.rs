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
        Insets, MeasuredEdge, MeasuredGraph, MeasuredNode, MeasuredPort, MeasuredRowAnchor,
        PlacedGraph, StructuralRouting, INTERFACE_LABEL_GAP, LABEL_INSET,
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
                let options = measured
                    .conventional_layout
                    .as_ref()
                    .map_or(options, |layout| LayoutOptions {
                        node_spacing: options.node_spacing.or_else(|| {
                            layout
                                .node_spacing
                                .as_ref()
                                .map(|hint| f64::from(hint.value))
                        }),
                        rank_spacing: options.rank_spacing.or_else(|| {
                            layout
                                .rank_spacing
                                .as_ref()
                                .map(|hint| f64::from(hint.value))
                        }),
                    });
                let input = Input::new(measured, options.node_spacing.unwrap_or(26.0))?;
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
    card_rows: HashMap<Id, Vec<MeasuredRowAnchor>>,
    same_rank: Vec<(Id, Id)>,
    adjacent: Vec<(Id, Id)>,
    node_spacing: f64,
}

impl<'a> Input<'a> {
    fn new(graph: &'a MeasuredGraph, node_spacing: f64) -> Result<Self, LayoutIssue> {
        let direction = graph
            .orientation
            .as_ref()
            .map(|hint| hint.value)
            .or_else(|| {
                graph
                    .conventional_layout
                    .as_ref()
                    .map(|layout| layout.default_direction)
            })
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
        for &(from, to, _) in &graph.placement_links {
            let from = nodes
                .get(&from)
                .filter(|node| !children.contains_key(&Some(node.id)));
            let to = nodes
                .get(&to)
                .filter(|node| !children.contains_key(&Some(node.id)));
            if !matches!((from, to), (Some(from), Some(to)) if from.parent == to.parent) {
                return Err(LayoutIssue::new(
                    "Invalid sibling placement link for Graphviz",
                ));
            }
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
        let mut card_rows: HashMap<_, Vec<_>> = HashMap::new();
        let mut same_rank = Vec::new();
        let mut diamond_pairs = Vec::new();
        for edge in &graph.edges {
            let rows = graph.row_anchors.get(&edge.id);
            if let Some(rows) = rows {
                for (id, row) in [edge.from, edge.to].into_iter().zip(rows) {
                    if let Some(row) = row {
                        let card = card_rows.entry(id).or_default();
                        if !card
                            .iter()
                            .any(|other: &MeasuredRowAnchor| other.row == row.row)
                        {
                            card.push(*row);
                        }
                    }
                }
            }
            // A lateral link between row anchors or beside a labelled diamond
            // needs a lane between the cards, even when parallel edges rank vertically.
            if matches!(direction, Direction::Up | Direction::Down)
                && !edge.hidden
                && !edge.no_rank
                && edge.from != edge.to
                && (rows.is_some() || graph.diamond_labels.contains_key(&edge.id))
                && nodes
                    .get(&edge.from)
                    .zip(nodes.get(&edge.to))
                    .is_some_and(|(from, to)| {
                        from.parent == to.parent
                            && !children.contains_key(&Some(edge.from))
                            && !children.contains_key(&Some(edge.to))
                    })
            {
                let intent = edge.direction.as_ref().map(|hint| hint.value).or_else(|| {
                    if graph.diamond_labels.contains_key(&edge.id) {
                        edge.track.map(|track| track.direction)
                    } else {
                        None
                    }
                });
                let pair = match intent {
                    Some(Direction::Right) => (edge.from, edge.to),
                    Some(Direction::Left) => (edge.to, edge.from),
                    _ => continue,
                };
                if !same_rank.contains(&pair) {
                    same_rank.push(pair);
                }
                if graph.diamond_labels.contains_key(&edge.id) && !diamond_pairs.contains(&pair) {
                    diamond_pairs.push(pair);
                }
            }
        }
        for rows in card_rows.values_mut() {
            rows.sort_by(|a, b| a.offset_y.total_cmp(&b.offset_y));
        }
        // Keep an isolated side-by-side pair adjacent so its labelled diamond
        // does not acquire a long detour over unrelated nodes on the same rank.
        let adjacent: Vec<_> = diamond_pairs
            .iter()
            .copied()
            .filter(|&(left, right)| {
                same_rank
                    .iter()
                    .filter(|&&(a, b)| a == left || a == right || b == left || b == right)
                    .count()
                    == 1
            })
            .collect();
        // Shared cards and parallel links need a clear lane without a
        // spacer node. Reserve the largest measured label gap in those cases.
        let node_spacing = diamond_pairs
            .iter()
            .filter(|&&(left, right)| {
                !adjacent.contains(&(left, right))
                    || links_between(graph, left, right)
                        .filter(|edge| !edge.hidden)
                        .nth(1)
                        .is_some()
            })
            .map(|&(left, right)| lateral_label_width(graph, left, right).ceil() + 2.0)
            .fold(node_spacing, f64::max);
        Ok(Self {
            graph,
            direction,
            children,
            ports,
            owner_ports,
            nodes,
            connected,
            card_rows,
            same_rank,
            adjacent,
            node_spacing,
        })
    }

    fn is_cluster(&self, id: Id) -> bool {
        self.children.contains_key(&Some(id)) || self.owner_ports.contains_key(&id)
    }

    fn note_insets(&self, id: Id) -> Option<Insets> {
        let lanes = self.graph.note_lanes.get(&id)?;
        let mut insets = Insets::default();
        for lane in lanes {
            lane.reserve(self.nodes[&id].size, &mut insets);
        }
        Some(insets)
    }

    fn is_compound_loop(&self, edge: &MeasuredEdge) -> bool {
        edge.from == edge.to && self.is_cluster(edge.from)
    }

    fn orthogonal(&self) -> bool {
        self.graph
            .conventional_layout
            .as_ref()
            .is_some_and(|layout| layout.routing == StructuralRouting::Orthogonal)
    }

    fn routing_attributes(&self) -> &str {
        if self.orthogonal() {
            "splines=ortho, forcelabels=true"
        } else {
            "splines=spline"
        }
    }

    fn dot(&self, options: LayoutOptions) -> String {
        let rankdir = match self.direction {
            Direction::Right => "LR",
            Direction::Left => "RL",
            Direction::Down => "TB",
            Direction::Up => "BT",
        };
        let mut dot = format!(
            "digraph G {{\ngraph [rankdir={rankdir}, compound=true, {}, nodesep={}, ranksep={}];\n\
             node [shape=box, label=\"\", fixedsize=true, margin=0];\nedge [dir=none];\n",
            self.routing_attributes(),
            self.node_spacing / 72.0,
            options.rank_spacing.unwrap_or(42.0) / 72.0,
        );
        let edges = self.dot_edges();
        for &(edge, early) in &edges {
            if early {
                self.write_edge(&mut dot, edge, true);
            }
        }
        self.write_children(&mut dot, None);
        for (edge, early) in edges {
            if !early {
                self.write_edge(&mut dot, edge, false);
            }
        }
        for &(from, to, min_ranks) in &self.graph.placement_links {
            writeln!(
                dot,
                "n{} -> n{} [style=invis,minlen={min_ranks}];",
                from.0, to.0
            )
            .unwrap();
        }
        dot.push_str("}\n");
        dot
    }

    fn shorten_parallel_links(&self) -> bool {
        self.graph
            .conventional_layout
            .as_ref()
            .is_some_and(|layout| layout.shorten_parallel_links)
    }

    fn dot_edges(&self) -> Vec<(&MeasuredEdge, bool)> {
        let edges = self
            .graph
            .edges
            .iter()
            .filter(|edge| !self.is_compound_loop(edge));
        if !self.orthogonal() {
            return edges.map(|edge| (edge, false)).collect();
        }
        // Parallel authored links are kept together at the first occurrence
        // of their endpoint pair, including links with reversed arrowheads.
        let mut positions = HashMap::new();
        let mut groups: Vec<Vec<&MeasuredEdge>> = Vec::new();
        for edge in edges {
            if edge.track.is_none() {
                groups.push(vec![edge]);
                continue;
            }
            let pair = (edge.from.min(edge.to), edge.from.max(edge.to));
            let index = *positions.entry(pair).or_insert(groups.len());
            if index == groups.len() {
                groups.push(Vec::new());
            }
            groups[index].push(edge);
        }
        let short = |edge: &MeasuredEdge| edge.track.is_some_and(|track| track.short);
        groups
            .into_iter()
            .flat_map(|group| {
                let shorten = self.shorten_parallel_links() && group.iter().any(|edge| short(edge));
                group
                    .into_iter()
                    .map(move |edge| (edge, shorten || short(edge)))
            })
            .collect()
    }

    fn write_children(&self, dot: &mut String, parent: Option<Id>) {
        for node in self.children.get(&parent).into_iter().flatten() {
            if !self
                .adjacent
                .iter()
                .any(|&(left, right)| node.id == left || node.id == right)
            {
                self.write_node(dot, node);
            }
        }
        for &(left, right) in &self.adjacent {
            if self.nodes[&left].parent == parent {
                writeln!(dot, "subgraph cluster_side_{} {{ margin=0;", left.0).unwrap();
                self.write_node(dot, self.nodes[&left]);
                self.write_node(dot, self.nodes[&right]);
                let width = lateral_label_width(self.graph, left, right);
                if width > self.node_spacing {
                    let gap = format!("gap{}", left.0);
                    let width = (width - 2.0 * self.node_spacing).max(1.0) / 72.0;
                    writeln!(dot, "{gap} [width={width},height=0.02,style=invis];").unwrap();
                    writeln!(dot, "{{rank=same; n{}; {gap}; n{};}}", left.0, right.0).unwrap();
                    writeln!(
                        dot,
                        "n{} -> {gap} -> n{} [style=invis,minlen=0]; }}",
                        left.0, right.0
                    )
                    .unwrap();
                } else {
                    writeln!(dot, "{{rank=same; n{}; n{};}} }}", left.0, right.0).unwrap();
                }
            }
        }
        for &(left, right) in &self.same_rank {
            if self.nodes[&left].parent == parent && !self.adjacent.contains(&(left, right)) {
                writeln!(dot, "{{rank=same; n{}; n{};}}", left.0, right.0).unwrap();
            }
        }
    }

    fn write_node(&self, dot: &mut String, node: &MeasuredNode) {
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
        } else if let Some(insets) = self.note_insets(node.id) {
            let label = note_lane_table(node.size, insets);
            writeln!(dot, "n{id} [shape=plain, fixedsize=false, label={label}];").unwrap();
        } else if let Some(rows) = self.card_rows.get(&node.id) {
            let label = row_table(node.size, rows);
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

    fn reversed(&self, edge: &MeasuredEdge) -> bool {
        if let Some(track) = edge.track {
            let forward = match (self.direction, track.direction) {
                (Direction::Left | Direction::Right, Direction::Up | Direction::Down) => {
                    Direction::Down
                }
                (Direction::Up | Direction::Down, Direction::Left | Direction::Right) => {
                    Direction::Right
                }
                (axis, _) => axis,
            };
            return track.direction == forward.reversed();
        }
        edge.direction
            .as_ref()
            .is_some_and(|hint| hint.value == self.direction.reversed())
    }

    fn write_edge(&self, dot: &mut String, edge: &MeasuredEdge, early: bool) {
        let reverse = self.reversed(edge);
        let [from, to] = if reverse {
            [edge.to, edge.from]
        } else {
            [edge.from, edge.to]
        };
        let id = edge.id.0;
        let tail = self.route_endpoint(edge, !reverse, true);
        let head = self.route_endpoint(edge, reverse, false);
        write!(dot, "{tail} -> {head} [id=e{id}").unwrap();
        if edge.hidden {
            dot.push_str(",style=invis");
        }
        if let Some(track) = edge.track {
            let min_ranks = if early && self.shorten_parallel_links() {
                0
            } else {
                track.min_ranks
            };
            write!(dot, ",minlen={min_ranks}").unwrap();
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
            let attribute = if self.orthogonal() { "xlabel" } else { "label" };
            write!(dot, ",{attribute}={}", blank_label(label.size)).unwrap();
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

    // Departure direction as seen from this semantic endpoint.
    fn departure(&self, edge: &MeasuredEdge, source: bool) -> Direction {
        let direction = edge.track.map_or(self.direction, |track| track.direction);
        if source {
            direction
        } else {
            direction.reversed()
        }
    }

    fn below_caption(&self, id: Id, departure: Direction) -> bool {
        departure == Direction::Down
            && self.graph.conventional_layout.is_some()
            && self.nodes.get(&id).is_some_and(|node| node.caption_anchor)
            && !self.is_cluster(id)
    }

    fn route_endpoint(&self, edge: &MeasuredEdge, source: bool, tail: bool) -> String {
        let (id, other) = if source {
            (edge.from, edge.to)
        } else {
            (edge.to, edge.from)
        };
        if let Some(row) = self
            .graph
            .row_anchors
            .get(&edge.id)
            .and_then(|rows| rows[usize::from(!source)])
        {
            let compass = if self.row_east(edge, source) {
                "e"
            } else {
                "w"
            };
            return format!("n{}:r{}:{compass}", id.0, row.row.0);
        }
        if self.direct_lateral_diamond(edge) {
            let compass = if self.row_east(edge, source) {
                "e"
            } else {
                "w"
            };
            return format!("n{}:{compass}", id.0);
        }
        let departure = self.departure(edge, source);
        // Rank a compound at its internal initial/final state when the flow
        // follows the diagram axis. lhead/ltail still clip at the original frame.
        let follows_axis = departure
            == if source {
                self.direction
            } else {
                self.direction.reversed()
            };
        let terminal = self
            .graph
            .compound_terminals
            .get(&id)
            .filter(|_| follows_axis && !self.inside(other, id))
            .and_then(|terminals| terminals[usize::from(source)])
            .filter(|terminal| {
                self.nodes
                    .get(terminal)
                    .is_some_and(|node| node.parent == Some(id))
            });
        self.endpoint(terminal.unwrap_or(id), departure, tail)
    }

    fn row_east(&self, edge: &MeasuredEdge, source: bool) -> bool {
        for &(left, right) in &self.same_rank {
            if [left, right] == [edge.from, edge.to] {
                return source;
            }
            if [right, left] == [edge.from, edge.to] {
                return !source;
            }
        }
        match edge.track.map(|_| self.departure(edge, source)) {
            Some(Direction::Left) => false,
            Some(Direction::Right) => true,
            None if self.direction == Direction::Right => source != self.reversed(edge),
            None if self.direction == Direction::Left => source == self.reversed(edge),
            _ => true,
        }
    }

    fn direct_lateral_diamond(&self, edge: &MeasuredEdge) -> bool {
        self.graph.diamond_labels.contains_key(&edge.id)
            && self.same_rank.iter().any(|&(left, right)| {
                [left, right] == [edge.from, edge.to] || [right, left] == [edge.from, edge.to]
            })
            // Let DOT separate parallel shafts and their approach points.
            && links_between(self.graph, edge.from, edge.to)
                .filter(|other| !other.hidden)
                .nth(1)
                .is_none()
    }

    fn endpoint(&self, id: Id, departure: Direction, tail: bool) -> String {
        if self.ports.contains_key(&id) {
            return format!("p{}", id.0);
        }
        if self.graph.note_lanes.contains_key(&id) && !self.is_cluster(id) {
            return format!("n{}:card", id.0);
        }
        if self.nodes[&id].glyph_size().is_some() && !self.is_cluster(id) {
            if self.below_caption(id, departure) {
                return format!("n{}:s", id.0);
            }
            if self.graph.conventional_layout.is_some() {
                let compass = match departure {
                    Direction::Right | Direction::Down => "e",
                    Direction::Left => "w",
                    Direction::Up => "n",
                };
                return format!("n{}:glyph:{compass}", id.0);
            }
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

fn lateral_label_width(graph: &MeasuredGraph, left: Id, right: Id) -> f64 {
    links_between(graph, left, right)
        .filter_map(|edge| {
            let clearance = graph.diamond_labels.get(&edge.id)?;
            let ends = graph.endpoint_labels.get(&edge.id)?;
            Some(
                ends.iter()
                    .flatten()
                    .map(|label| label.size.width + clearance.horizontal_gap())
                    .fold(0.0, f64::max),
            )
        })
        .fold(0.0, f64::max)
}

fn links_between(
    graph: &MeasuredGraph,
    left: Id,
    right: Id,
) -> impl Iterator<Item = &MeasuredEdge> {
    graph.edges.iter().filter(move |edge| {
        [edge.from, edge.to] == [left, right] || [edge.to, edge.from] == [left, right]
    })
}

fn row_table(size: Size, rows: &[MeasuredRowAnchor]) -> String {
    let mut cells = Vec::new();
    let mut top = 0.0;
    for row in rows {
        let port_top = row.offset_y.round() - 1.0;
        if port_top > top {
            cells.push(cell(
                Size {
                    height: port_top - top,
                    ..size
                },
                "",
            ));
        }
        cells.push(cell(
            Size {
                height: 2.0,
                ..size
            },
            &format!(" PORT=\"r{}\"", row.row.0),
        ));
        top = port_top + 2.0;
    }
    if size.height > top {
        cells.push(cell(
            Size {
                height: size.height - top,
                ..size
            },
            "",
        ));
    }
    blank_table(&cells)
}

fn blank_table(rows: &[String]) -> String {
    format!(
        "<<TABLE BORDER=\"0\" CELLBORDER=\"0\" CELLPADDING=\"0\" CELLSPACING=\"0\">{}</TABLE>>",
        rows.join(""),
    )
}

fn cell(size: Size, attrs: &str) -> String {
    format!("<TR>{}</TR>", table_cell(size, attrs))
}

fn table_cell(size: Size, attrs: &str) -> String {
    format!(
        "<TD{attrs} WIDTH=\"{:.0}\" HEIGHT=\"{:.0}\" FIXEDSIZE=\"TRUE\"></TD>",
        size.width.ceil().max(1.0),
        size.height.ceil().max(1.0),
    )
}

fn note_lane_table(card: Size, insets: Insets) -> String {
    let columns = 1 + usize::from(insets.left > 0.0) + usize::from(insets.right > 0.0);
    let width = card.width.ceil() + insets.left + insets.right;
    let spacer = |height| cell(Size { width, height }, &format!(" COLSPAN=\"{columns}\""));
    let mut rows = Vec::new();
    if insets.top > 0.0 {
        rows.push(spacer(insets.top));
    }
    let mut row = "<TR>".to_owned();
    if insets.left > 0.0 {
        row.push_str(&table_cell(
            Size {
                width: insets.left,
                ..card
            },
            "",
        ));
    }
    row.push_str(&table_cell(card, " PORT=\"card\""));
    if insets.right > 0.0 {
        row.push_str(&table_cell(
            Size {
                width: insets.right,
                ..card
            },
            "",
        ));
    }
    row.push_str("</TR>");
    rows.push(row);
    if insets.bottom > 0.0 {
        rows.push(spacer(insets.bottom));
    }
    blank_table(&rows)
}
