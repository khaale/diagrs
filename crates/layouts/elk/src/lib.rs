//! ELK Layered placement for measured structural diagrams.

use std::collections::{BTreeMap, HashMap};

use diagrs_graphics::{
    LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, MeasuredText,
    OccurrenceId as Id, PlacedNote, Point, Rect, Size, Strength,
};
use diagrs_structural::{
    presentation::{
        MeasuredEdge, MeasuredGraph, MeasuredNode, MeasuredPort, MeasuredRowAnchor, PlacedEdge,
        PlacedGraph, PlacedNode, PlacedPort, Side, INTERFACE_LABEL_GAP, LABEL_INSET,
    },
    Direction,
};
use serde_json::{json, Value};

mod plantuml;
mod routing;

pub use plantuml::PlantUml;

const CHANNEL_RESTARTS: u64 = 8;
const MAX_RESTART_GRAPH_ITEMS: usize = 32;
const MAX_DENSE_GRAPH_ITEMS: usize = 256;
const MAX_COMPACT_NOTE_NODES: usize = 96;
const COMPACT_EDGE_RANGE: std::ops::RangeInclusive<usize> = 8..=64;
const MAX_DENSE_ROUTE_POINTS: usize = 4096;

/// Application defaults in logical pixels. A call may override either spacing.
pub struct Elk {
    pub rank_spacing: f64,
    pub node_spacing: f64,
}

impl Default for Elk {
    fn default() -> Self {
        Self {
            rank_spacing: 22.0,
            node_spacing: 20.0,
        }
    }
}

impl Elk {
    fn with_spacing_defaults(&self, options: LayoutOptions) -> LayoutOptions {
        LayoutOptions {
            rank_spacing: options.rank_spacing.or(Some(self.rank_spacing)),
            node_spacing: options.node_spacing.or(Some(self.node_spacing)),
        }
    }
}

impl LayoutEngine<MeasuredGraph, PlacedGraph> for Elk {
    fn capabilities(&self) -> LayoutCapabilities {
        LayoutCapabilities {
            rank_spacing: true,
            node_spacing: true,
        }
    }

    fn place(
        &self,
        graph: &MeasuredGraph,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
        self.place_with_mode(graph, options, LayoutMode::Generic)
    }
}

impl Elk {
    fn place_with_mode(
        &self,
        graph: &MeasuredGraph,
        options: LayoutOptions,
        mode: LayoutMode,
    ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
        let options = match mode {
            LayoutMode::Generic => self.with_spacing_defaults(options),
            LayoutMode::PlantUmlComponent => options,
        };
        options.validate(self.capabilities())?;
        if graph.edges.iter().any(|edge| edge.no_rank) {
            let mut ranked = graph.clone();
            ranked.edges.retain(|edge| !edge.no_rank);
            let mut result = self.place_with_mode(&ranked, options, mode)?;
            let ranked_edges = std::mem::take(&mut ranked.edges);
            ranked.edges.extend(
                graph
                    .edges
                    .iter()
                    .filter(|edge| edge.no_rank && !edge.hidden)
                    .cloned(),
            );
            if !ranked.edges.is_empty() {
                routing::route_unranked(&ranked, &ranked_edges, &mut result.placement);
            }
            ranked.clear_diamond_labels(&mut result.placement);
            return Ok(result);
        }
        let input = Input::new(graph, mode.axis(graph), mode);
        if mode == LayoutMode::PlantUmlComponent {
            match plantuml::place(&input, options) {
                Ok(mut selected) => {
                    graph.clear_diamond_labels(&mut selected.placement);
                    return Ok(selected);
                }
                Err(reason) => {
                    let mut selected = self.place_fallback(&input, options)?;
                    selected.warnings.push(LayoutIssue::new(format!(
                        "ELK Component placement recovered with compatibility routing: {reason}"
                    )));
                    return Ok(selected);
                }
            }
        }
        self.place_fallback(&input, options)
    }

    fn place_fallback(
        &self,
        input: &Input<'_>,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
        let options = self.with_spacing_defaults(options);
        let graph = input.graph;
        let best = match place_graph(input, input.graph(options, PlacementProfile::Primary)) {
            Ok(placement) => placement,
            Err(error) if hierarchy_port_mismatch(&error) => {
                let mut request = input.graph(options, PlacementProfile::Primary);
                update_layout_options(&mut request, &|options| {
                    options["elk.layered.crossingMinimization.strategy"] = json!("NONE");
                });
                let mut recovered = place_graph(input, request).map_err(|_| error)?;
                recovered.warnings.push(LayoutIssue::new(
                    "ELK Layer Sweep could not order hierarchical ports. Placement used ELK without crossing minimization.",
                ));
                let mut selected = try_compact_placement(graph, input, options, recovered);
                if selected.warnings.is_empty() {
                    selected.warnings.push(LayoutIssue::new(
                        "ELK Layer Sweep could not order hierarchical ports. Placement retried with flexible implicit sides.",
                    ));
                }
                let mut selected = try_note_placement(graph, input, options, selected);
                graph.clear_diamond_labels(&mut selected.placement);
                return Ok(selected);
            }
            Err(error) => return Err(error),
        };
        // Fixed terminals and authored relative ordering stay with their primary
        // engine result. Only retry compact, unconstrained compound graphs.
        let best = if input.simple_placement()
            && graph.nodes.len() <= MAX_RESTART_GRAPH_ITEMS
            && graph.edges.len() <= MAX_RESTART_GRAPH_ITEMS
            && graph.annotations.is_empty()
            && graph.edges.iter().all(|edge| edge.direction.is_none())
            && graph.nodes.iter().all(|node| node.glyph_size().is_none())
        {
            retry_compound_placement(graph, input, options, best)
        } else {
            best
        };
        let best = try_compact_placement(graph, input, options, best);
        let best = try_dense_placement(graph, input, options, best);
        let mut selected = try_note_placement(graph, input, options, best);
        graph.clear_diamond_labels(&mut selected.placement);
        Ok(selected)
    }
}

fn retry_compound_placement(
    graph: &MeasuredGraph,
    input: &Input<'_>,
    options: LayoutOptions,
    mut best: LayoutOutput<PlacedGraph>,
) -> LayoutOutput<PlacedGraph> {
    let baseline = routing::quality(&best.placement);
    if baseline.crossings == 0 {
        return best;
    }
    let size = best.placement.size;
    let mut best_quality = baseline;
    let request = input.graph(options, PlacementProfile::Primary);
    // Layer Sweep uses a seed to break ordering ties. Evaluate a bounded,
    // deterministic set on the final shafts, where frame crossings are free
    // and headings still occupy space.
    for seed in 1..=CHANNEL_RESTARTS {
        let mut candidate = request.clone();
        configure_channels(&mut candidate, seed);
        let Ok(candidate) = place_graph(input, candidate) else {
            continue;
        };
        let candidate_size = candidate.placement.size;
        if candidate_size.width > size.width * 1.15
            || candidate_size.height > size.height * 1.15
            || candidate_size.width * candidate_size.height > size.width * size.height * 1.05
        {
            continue;
        }
        let quality = routing::quality(&candidate.placement);
        if quality.crossings < baseline.crossings
            && quality.bends <= baseline.bends
            && quality.length <= baseline.length
            && !quality.contacts
            && quality.better_than(best_quality)
            && routing::placement_clear(graph, &candidate.placement)
        {
            best = candidate;
            best_quality = quality;
        }
    }
    best
}

fn try_compact_placement(
    graph: &MeasuredGraph,
    input: &Input<'_>,
    options: LayoutOptions,
    mut best: LayoutOutput<PlacedGraph>,
) -> LayoutOutput<PlacedGraph> {
    if !input.simple_placement()
        || !COMPACT_EDGE_RANGE.contains(&graph.edges.len())
        || graph.nodes.len() > MAX_DENSE_GRAPH_ITEMS
        || !dense_route_budget(&best.placement)
        || graph
            .edges
            .iter()
            .any(|edge| edge.hidden || edge.from == edge.to)
    {
        return best;
    }
    let baseline = if graph.nodes.iter().any(|node| node.glyph_size().is_some()) {
        let mut projected = best.placement.clone();
        routing::detour_endpoint_labels(graph, &mut projected, false);
        routing::quality(&projected)
    } else {
        routing::quality(&best.placement)
    };
    if baseline.crossings == 0 {
        return best;
    }

    let original = best.placement.size;
    let mut best_quality = baseline;
    let labeled = graph.edges.iter().any(|edge| edge.label.is_some());
    for profile in [PlacementProfile::FreeStandard, PlacementProfile::FreeSimple] {
        let request = input.graph(options, profile);
        let Ok(mut candidate) = read_graph(input, request) else {
            continue;
        };
        if !candidate.warnings.is_empty() {
            continue;
        }
        if !dense_route_budget(&candidate.placement)
            || !compound_bounds_clear(graph, &candidate.placement)
        {
            continue;
        }
        let native = candidate.placement.clone();
        let refine = labeled || profile == PlacementProfile::FreeSimple;
        for keep_lanes in [true, false] {
            let placed = &mut candidate.placement;
            if !keep_lanes {
                *placed = native.clone();
            }
            if refine {
                if keep_lanes {
                    routing::refine_compact(graph, placed);
                } else {
                    routing::refine(graph, placed);
                }
            }
            routing::detour_endpoint_labels(graph, placed, true);
            let repaired = if keep_lanes {
                routing::repair_compact_clearance(graph, placed)
            } else {
                routing::repair_native_shaft_clearance(graph, placed)
            };
            if !repaired
                || !routing::repair_label_clearance(graph, placed)
                || !dense_route_budget(placed)
                || !shafts_fit_viewport(placed)
            {
                continue;
            }
            if !keep_lanes {
                routing::restore_clear_lanes(graph, placed, &native);
                if !dense_route_budget(placed) || !shafts_fit_viewport(placed) {
                    continue;
                }
            }
            let size = placed.size;
            if size.width * size.height > original.width * original.height * 1.05 {
                continue;
            }
            let quality = routing::quality(placed);
            if !quality.contacts
                && quality.crossings < baseline.crossings
                && quality.bends <= baseline.bends
                && quality.length <= baseline.length
            {
                if quality.better_than(best_quality) {
                    best = candidate;
                    best_quality = quality;
                }
                break;
            }
        }
        if best_quality.crossings == 0 {
            break;
        }
    }
    best
}

fn shafts_fit_viewport(placed: &PlacedGraph) -> bool {
    placed
        .edges
        .values()
        .flat_map(|edge| &edge.route)
        .chain(placed.notes.values().flat_map(|note| &note.leader))
        .all(|point| {
            (-EPSILON..=placed.size.width + EPSILON).contains(&point.x)
                && (-EPSILON..=placed.size.height + EPSILON).contains(&point.y)
        })
}

fn compound_bounds_clear(graph: &MeasuredGraph, placed: &PlacedGraph) -> bool {
    let fits = |inner: Rect, outer: Rect| {
        inner.origin.x >= outer.origin.x - EPSILON
            && inner.origin.y >= outer.origin.y - EPSILON
            && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width + EPSILON
            && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height + EPSILON
    };
    let viewport = Rect {
        origin: Point::default(),
        size: placed.size,
    };
    placed
        .notes
        .values()
        .all(|note| fits(note.bounds, viewport))
        && graph.nodes.iter().all(|node| {
            let outer = node.parent.map_or(
                Rect {
                    origin: Point::default(),
                    size: placed.size,
                },
                |id| placed.nodes[&id].bounds,
            );
            fits(placed.nodes[&node.id].bounds, outer)
        })
}

fn try_dense_placement(
    graph: &MeasuredGraph,
    input: &Input<'_>,
    options: LayoutOptions,
    baseline: LayoutOutput<PlacedGraph>,
) -> LayoutOutput<PlacedGraph> {
    if !input.simple_placement()
        || graph.nodes.len() > MAX_DENSE_GRAPH_ITEMS
        || !(MAX_RESTART_GRAPH_ITEMS + 1..=MAX_DENSE_GRAPH_ITEMS).contains(&graph.edges.len())
        || !dense_route_budget(&baseline.placement)
        || graph.nodes.iter().any(|node| node.glyph_size().is_some())
        || graph.edges.iter().any(|edge| {
            edge.hidden || edge.from == edge.to || edge.direction.is_some() || edge.label.is_some()
        })
    {
        return baseline;
    }

    // Standard cross-axis compaction leaves more room for parallel tracks.
    // In a portless graph, FIXED_SIDE unnecessarily constrains synthesized
    // hierarchical ports. The measured nodes and relation ends stay the same.
    let request = input.graph(options, PlacementProfile::Wide);
    let Ok(mut candidate) = read_graph(input, request) else {
        return baseline;
    };
    let original = baseline.placement.size;
    let size = candidate.placement.size;
    if size.width * size.height > original.width * original.height * 1.65
        || !dense_route_budget(&candidate.placement)
        || !routing::repair_native_shaft_clearance(graph, &mut candidate.placement)
        || !dense_route_budget(&candidate.placement)
    {
        return baseline;
    }
    let before = routing::quality(&baseline.placement);
    let after = routing::quality(&candidate.placement);
    if !after.contacts
        && after.crossings * 4 < before.crossings * 3
        && after.bends <= before.bends
        && after.length <= before.length * 1.3
    {
        candidate
    } else {
        baseline
    }
}

fn dense_route_budget(placed: &PlacedGraph) -> bool {
    placed
        .edges
        .values()
        .map(|edge| edge.route.len())
        .chain(placed.notes.values().map(|note| note.leader.len()))
        .sum::<usize>()
        <= MAX_DENSE_ROUTE_POINTS
}

fn try_note_placement(
    graph: &MeasuredGraph,
    previous_input: &Input<'_>,
    options: LayoutOptions,
    baseline: LayoutOutput<PlacedGraph>,
) -> LayoutOutput<PlacedGraph> {
    if graph.notes.is_empty()
        || graph.notes.len() > 16
        || !graph.ports.is_empty()
        || graph.nodes.len() > MAX_COMPACT_NOTE_NODES
        || graph.edges.len() > *COMPACT_EDGE_RANGE.end()
        || graph
            .edges
            .iter()
            .any(|edge| edge.hidden || edge.from == edge.to)
        || !dense_route_budget(&baseline.placement)
    {
        return baseline;
    }
    let axis = previous_input.axis.for_notes(graph);
    let input = Input::new(graph, axis, previous_input.mode);
    let mut request = input.graph(options, PlacementProfile::FreeStandard);
    add_reference_notes(graph, &mut request, PlacementProfile::FreeStandard);
    let previous = routing::quality(&baseline.placement);
    let size = baseline.placement.size;
    let maximum_area = size.width * size.height * 1.35;
    // Cross-axis sides depend on the layer order. Try the ordinary order and
    // an alternate start that favors the authored node order.
    let cross_axis = graph
        .notes
        .iter()
        .any(|note| Axis::of_note(note.side) != axis);
    for alternate in [false, true] {
        if alternate && !cross_axis {
            break;
        }
        let mut attempt = request.clone();
        if alternate {
            update_layout_options(&mut attempt, &|options| {
                options["elk.randomSeed"] = json!(6);
            });
            attempt["layoutOptions"]["elk.layered.considerModelOrder.strategy"] =
                json!("PREFER_NODES");
        }
        let Ok(mut candidate) = read_graph(&input, attempt) else {
            continue;
        };
        if !candidate.warnings.is_empty()
            || !compound_bounds_clear(graph, &candidate.placement)
            || !dense_route_budget(&candidate.placement)
        {
            continue;
        }
        let initial = candidate.placement.size;
        if !graph.edges.is_empty() && initial.width * initial.height > maximum_area {
            if !alternate {
                break;
            }
            continue;
        }
        if !notes_on_authored_sides(graph, &candidate.placement) {
            continue;
        }
        let native = candidate.placement.clone();
        for refine in [true, false] {
            let placed = &mut candidate.placement;
            if refine {
                routing::refine_compact(graph, placed);
            } else {
                *placed = native.clone();
            }
            routing::detour_endpoint_labels(graph, placed, true);
            if !routing::repair_compact_clearance(graph, placed)
                || !routing::repair_label_clearance(graph, placed)
                || !routing::note_leaders_clear(graph, placed)
                || !dense_route_budget(placed)
                || !shafts_fit_viewport(placed)
            {
                continue;
            }
            let quality = routing::quality(placed);
            if !quality.contacts
                && quality.crossings <= previous.crossings
                && quality.bends <= previous.bends + previous.bends / 4
                && quality.length <= previous.length * 1.2
                && (graph.edges.is_empty()
                    || placed.size.width * placed.size.height <= maximum_area)
            {
                routing::notes::place(graph, placed, true, maximum_area);
                candidate.warnings = baseline.warnings;
                return candidate;
            }
        }
    }
    let mut baseline = baseline;
    routing::notes::place(
        graph,
        &mut baseline.placement,
        false,
        size.width * size.height * 1.5,
    );
    baseline
}

fn notes_on_authored_sides(graph: &MeasuredGraph, placement: &PlacedGraph) -> bool {
    graph.notes.iter().all(|note| {
        let Some(body) = placement
            .notes
            .get(&note.annotation)
            .map(|note| note.bounds)
        else {
            return false;
        };
        let Some(target) = placement.nodes.get(&note.target).map(|node| node.bounds) else {
            return false;
        };
        let x = |rect: Rect| rect.origin.x + rect.size.width / 2.0;
        let y = |rect: Rect| rect.origin.y + rect.size.height / 2.0;
        let delta = match note.side {
            Side::East => x(body) - x(target),
            Side::West => x(target) - x(body),
            Side::South => y(body) - y(target),
            Side::North => y(target) - y(body),
        };
        // Layered layout can keep a cross-axis note centered on its target.
        delta >= -1.0
    })
}

fn note_ids(index: usize) -> (String, String) {
    (format!("note-{index}"), format!("note-leader-{index}"))
}

fn note_precedes_target(side: Side) -> bool {
    matches!(side, Side::North | Side::West)
}

fn add_reference_notes(graph: &MeasuredGraph, request: &mut Value, profile: PlacementProfile) {
    for note in &graph.notes {
        let (id, leader) = note_ids(note.annotation);
        let mut node = json!({
            "id": id, "width": note.size.width, "height": note.size.height,
        });
        if profile == PlacementProfile::PlantUml {
            node["labels"] = json!([plantuml::leaf_label(note.size)]);
        }
        request["children"]
            .as_array_mut()
            .expect("ELK root children")
            .push(node);
        let target = name(note.target);
        let (from, to) = if note_precedes_target(note.side) {
            (id, target)
        } else {
            (target, id)
        };
        request["edges"]
            .as_array_mut()
            .expect("ELK root edges")
            .push(json!({
                "id": leader, "sources": [from], "targets": [to],
            }));
    }
}

fn place_graph(
    input: &Input<'_>,
    request: Value,
) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
    let mut output = read_graph(input, request)?;
    routing::refine(input.graph, &mut output.placement);
    Ok(output)
}

fn read_graph(input: &Input<'_>, request: Value) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
    let laid_out = elk_layout::layout_value(request, "{}")
        .map_err(|error| LayoutIssue::new(format!("ELK Layered: {error}")))?;
    Geometry::read(input, &laid_out)
}

// elk-layout 0.12.3 reports this failure as a string after catching the
// upstream exception. Other configuration and geometry failures propagate.
fn hierarchy_port_mismatch(error: &LayoutIssue) -> bool {
    error.message.starts_with(
        "ELK Layered: org.eclipse.elk.core.UnsupportedConfigurationException: Expected ",
    ) && error
        .message
        .contains(" hierarchical ports, but found only ")
}

fn update_layout_options(node: &mut Value, update: &impl Fn(&mut Value)) {
    update(&mut node["layoutOptions"]);
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            update_layout_options(child, update);
        }
    }
}

fn configure_channels(node: &mut Value, seed: u64) {
    update_layout_options(node, &|options| {
        options["elk.randomSeed"] = json!(seed);
        options["elk.layered.layering.strategy"] = json!("LONGEST_PATH");
        options["elk.layered.spacing.edgeNodeBetweenLayers"] = json!(5);
        options["elk.layered.spacing.edgeEdgeBetweenLayers"] = json!(5);
        options["elk.spacing.edgeNode"] = json!(12);
        options["elk.spacing.edgeEdge"] = json!(12);
    });
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    fn for_graph(graph: &MeasuredGraph) -> Self {
        graph
            .orientation
            .as_ref()
            .or_else(|| graph.edges.iter().find_map(|edge| edge.direction.as_ref()))
            .map(|hint| hint.value)
            .or(graph.default_direction)
            .map_or(Self::Horizontal, Self::of)
    }

    fn of_note(side: Side) -> Self {
        match side {
            Side::East | Side::West => Self::Horizontal,
            Side::North | Side::South => Self::Vertical,
        }
    }

    fn for_notes(self, graph: &MeasuredGraph) -> Self {
        // With only note leaders, a common authored note axis can guide ranks.
        if graph.edges.is_empty() && graph.orientation.is_none() {
            if let Some(first) = graph.notes.first() {
                let axis = Self::of_note(first.side);
                if graph
                    .notes
                    .iter()
                    .all(|note| Self::of_note(note.side) == axis)
                {
                    return axis;
                }
            }
        }
        self
    }

    fn of(direction: Direction) -> Self {
        match direction {
            Direction::Left | Direction::Right => Self::Horizontal,
            Direction::Up | Direction::Down => Self::Vertical,
        }
    }

    fn reverses(self, edge: &MeasuredEdge) -> bool {
        edge.direction.as_ref().is_some_and(|constraint| {
            Self::of(constraint.value) == self
                && matches!(constraint.value, Direction::Left | Direction::Up)
        })
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum LayoutMode {
    Generic,
    PlantUmlComponent,
}

impl LayoutMode {
    fn axis(self, graph: &MeasuredGraph) -> Axis {
        match self {
            Self::Generic => Axis::for_graph(graph),
            Self::PlantUmlComponent => graph
                .orientation
                .as_ref()
                .map_or(Axis::Vertical, |hint| Axis::of(hint.value))
                .for_notes(graph),
        }
    }

    fn reverses(self, graph: &MeasuredGraph, axis: Axis, edge: &MeasuredEdge) -> bool {
        match self {
            Self::Generic => generic_reverses(graph, axis, edge),
            // The track includes the shaft direction when no modifier is authored.
            // Lowering normalizes it to semantic endpoint order. Sideways rotation
            // exchanges Left with Up and Right with Down, preserving inversion.
            Self::PlantUmlComponent => matches!(
                edge.track
                    .map(|track| track.direction)
                    .or_else(|| edge.direction.as_ref().map(|hint| hint.value)),
                Some(Direction::Left | Direction::Up)
            ),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum PlacementProfile {
    Primary,
    FreeSimple,
    FreeStandard,
    Wide,
    PlantUml,
}

struct Input<'a> {
    graph: &'a MeasuredGraph,
    nodes: HashMap<Option<Id>, Vec<&'a MeasuredNode>>,
    ports: HashMap<Id, Vec<&'a MeasuredPort>>,
    edges: &'a [MeasuredEdge],
    endpoint_labels: &'a BTreeMap<Id, [Option<MeasuredText>; 2]>,
    row_anchors: &'a BTreeMap<Id, [Option<MeasuredRowAnchor>; 2]>,
    row_ports: HashMap<Id, BTreeMap<String, (MeasuredRowAnchor, bool)>>,
    axis: Axis,
    mode: LayoutMode,
    port_label_gap: Size,
}

fn name(id: Id) -> String {
    format!("o{}", id.0)
}

fn center_label_id(edge: Id) -> String {
    format!("center-{}", edge.0)
}

fn endpoint_label_id(edge: Id, end: usize) -> String {
    format!("endpoint-{}-{end}", edge.0)
}

fn generic_reverses(graph: &MeasuredGraph, axis: Axis, edge: &MeasuredEdge) -> bool {
    // Keep parallel member links between a pair of cards in the same lane.
    // The explicit direction establishes the pair order for ELK ranking.
    if axis == Axis::Horizontal && graph.row_anchors.contains_key(&edge.id) {
        for other in &graph.edges {
            if other.hidden || !graph.row_anchors.contains_key(&other.id) {
                continue;
            }
            let opposite = [other.to, other.from] == [edge.from, edge.to];
            if !opposite && [other.from, other.to] != [edge.from, edge.to] {
                continue;
            }
            match other.direction.as_ref().map(|hint| hint.value) {
                Some(Direction::Left) => return !opposite,
                Some(Direction::Right) => return opposite,
                _ => {}
            }
        }
    }
    axis.reverses(edge)
}

fn row_port(
    axis: Axis,
    edge: &MeasuredEdge,
    end: usize,
    row: MeasuredRowAnchor,
    reversed: bool,
) -> (String, bool) {
    let east = if axis == Axis::Horizontal {
        (end == 0) != reversed
    } else {
        match edge.direction.as_ref().map(|hint| hint.value) {
            Some(Direction::Right) => end == 0,
            Some(Direction::Left) => end == 1,
            _ => true,
        }
    };
    (
        format!("row-{}-{}", row.row.0, if east { "e" } else { "w" }),
        east,
    )
}

fn label(text: &MeasuredText) -> Value {
    let content = text
        .lines
        .iter()
        .map(|line| line.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    json!({ "text": content, "width": text.size.width, "height": text.size.height })
}

impl<'a> Input<'a> {
    fn new(graph: &'a MeasuredGraph, axis: Axis, mode: LayoutMode) -> Self {
        let mut nodes = HashMap::<_, Vec<_>>::new();
        let mut ports = HashMap::<_, Vec<_>>::new();
        for node in &graph.nodes {
            nodes.entry(node.parent).or_default().push(node);
        }
        for port in &graph.ports {
            ports.entry(port.owner).or_default().push(port);
        }
        let port_label_gap = graph.ports.iter().fold(Size::default(), |gap, port| Size {
            width: gap.width.max(port.size.width / 2.0 + 2.0),
            height: gap.height.max(port.size.height / 2.0 + 2.0),
        });
        let mut row_ports: HashMap<_, BTreeMap<_, _>> = HashMap::new();
        for edge in &graph.edges {
            if let Some(rows) = graph.row_anchors.get(&edge.id) {
                for (end, owner) in [edge.from, edge.to].into_iter().enumerate() {
                    if let Some(row) = rows[end] {
                        let (name, east) =
                            row_port(axis, edge, end, row, mode.reverses(graph, axis, edge));
                        row_ports
                            .entry(owner)
                            .or_default()
                            .insert(name, (row, east));
                    }
                }
            }
        }
        Self {
            graph,
            nodes,
            ports,
            edges: &graph.edges,
            endpoint_labels: &graph.endpoint_labels,
            row_anchors: &graph.row_anchors,
            row_ports,
            axis,
            mode,
            port_label_gap,
        }
    }

    fn graph(&self, options: LayoutOptions, profile: PlacementProfile) -> Value {
        let direction = match self.axis {
            Axis::Horizontal => "RIGHT",
            Axis::Vertical => "DOWN",
        };
        let mut graph = json!({
            "id": "root",
            "layoutOptions": {
                "elk.algorithm": "layered",
                "elk.direction": direction,
                "elk.edgeRouting": "ORTHOGONAL",
                "elk.hierarchyHandling": "INCLUDE_CHILDREN",
                "elk.json.shapeCoords": "ROOT",
                "elk.json.edgeCoords": "ROOT",
                "elk.padding": "[top=10,left=10,bottom=10,right=10]",
                "elk.spacing.labelNode": INTERFACE_LABEL_GAP,
            },
            "children": self.children(None, profile),
            "edges": self.edges.iter()
                .map(|edge| self.edge(edge, profile))
                .collect::<Vec<_>>(),
        });
        // Simple placement aligns successive compound ranks in the vertical
        // flow. Keep the standard strategy on graphs with fixed-side ports.
        configure_nodes(
            &mut graph,
            options,
            self.port_label_gap,
            self.simple_placement()
                && matches!(
                    profile,
                    PlacementProfile::Primary | PlacementProfile::FreeSimple
                ),
            profile,
        );
        graph
    }

    fn simple_placement(&self) -> bool {
        self.axis == Axis::Vertical
            && self.ports.is_empty()
            && self.nodes.keys().any(Option::is_some)
    }

    fn children(&self, parent: Option<Id>, profile: PlacementProfile) -> Vec<Value> {
        self.nodes
            .get(&parent)
            .into_iter()
            .flatten()
            .map(|node| self.node(node, profile))
            .collect()
    }

    fn node(&self, node: &MeasuredNode, profile: PlacementProfile) -> Value {
        if let Some(glyph) = node.glyph_size() {
            let label = node.label_size();
            // The glyph and its external label have the same arrangement in
            // both flow directions. Reserve the label envelope in ELK itself.
            return json!({
                "id": name(node.id), "width": glyph.width, "height": glyph.height,
                "labels": [{
                    "text": "glyph label", "width": node.external_label_width(), "height": label.height
                }],
                "layoutOptions": { "elk.nodeLabels.placement": "[OUTSIDE, V_BOTTOM, H_CENTER]" },
            });
        }
        let children = self.children(Some(node.id), profile);
        let header = node.header_height();
        let route_inset = if matches!(
            profile,
            PlacementProfile::FreeStandard | PlacementProfile::Wide
        ) && !children.is_empty()
        {
            routing::HEADING_ROUTE_INSET
        } else {
            LABEL_INSET
        };
        let padding = if profile == PlacementProfile::PlantUml && !children.is_empty() {
            plantuml::group_padding(header, 0.0)
        } else {
            let top = header + LABEL_INSET + route_inset;
            format!("[top={top},left=10,bottom=10,right=10]")
        };
        let owners_ports = self.ports.get(&node.id).into_iter().flatten();
        let mut ports = owners_ports
            .map(|port| {
                let side = match port.side.value {
                    Side::North => "NORTH",
                    Side::East => "EAST",
                    Side::South => "SOUTH",
                    Side::West => "WEST",
                };
                json!({
                    "id": name(port.id), "width": 0.0, "height": 0.0,
                    "layoutOptions": { "elk.port.side": side },
                    "labels": [label(&port.label)],
                })
            })
            .collect::<Vec<_>>();
        let rows = self.row_ports.get(&node.id);
        for (id, (row, east)) in rows.into_iter().flatten() {
            ports.push(json!({
                "id": id, "width": 0.0, "height": 0.0,
                "x": if *east { node.size.width } else { 0.0 }, "y": row.offset_y,
                "layoutOptions": { "elk.port.side": if *east { "EAST" } else { "WEST" } },
            }));
        }
        let fixed_side = profile == PlacementProfile::Primary || !ports.is_empty();
        let mut result = json!({
            "id": name(node.id), "width": node.size.width, "height": node.size.height,
            "ports": ports,
            "layoutOptions": {
                "elk.portLabels.placement": "[OUTSIDE, NEXT_TO_PORT_IF_POSSIBLE]",
                "elk.nodeSize.constraints": "[MINIMUM_SIZE, PORTS, PORT_LABELS]",
                "elk.nodeSize.minimum": format!("({}, {})", node.size.width, node.size.height),
                "elk.padding": padding,
            },
        });
        if rows.is_some() {
            result["layoutOptions"]["elk.portConstraints"] = json!("FIXED_POS");
        } else if fixed_side {
            result["layoutOptions"]["elk.portConstraints"] = json!("FIXED_SIDE");
        }
        if !children.is_empty() {
            // ELK sizes a compound from its children. Represent the already
            // measured heading as an inside label so that size participates
            // in the parent and sibling layout. Vertical space is in padding.
            if profile == PlacementProfile::PlantUml && ports.is_empty() {
                let options = result["layoutOptions"]
                    .as_object_mut()
                    .expect("layout options");
                options.remove("elk.nodeSize.constraints");
                options.remove("elk.nodeSize.minimum");
            } else if !node.labels.is_empty() {
                result["labels"] = json!([{
                    "text": "compound heading", "width": node.size.width, "height": 0.0,
                }]);
                result["layoutOptions"]["elk.nodeLabels.placement"] =
                    json!("[INSIDE, V_TOP, H_CENTER]");
                result["layoutOptions"]["elk.nodeSize.constraints"] =
                    json!("[MINIMUM_SIZE, PORTS, PORT_LABELS, NODE_LABELS]");
            }
            result["children"] = Value::Array(children);
        } else if profile == PlacementProfile::PlantUml {
            result["labels"] = json!([plantuml::leaf_label(node.size)]);
        }
        result
    }

    fn reverses(&self, edge: &MeasuredEdge) -> bool {
        self.mode.reverses(self.graph, self.axis, edge)
    }

    fn edge(&self, edge: &MeasuredEdge, profile: PlacementProfile) -> Value {
        let reversed = self.reverses(edge);
        let endpoint = |end: usize, owner| {
            self.row_anchors
                .get(&edge.id)
                .and_then(|rows| rows[end])
                .map_or_else(
                    || name(owner),
                    |row| row_port(self.axis, edge, end, row, reversed).0,
                )
        };
        let mut endpoints = [endpoint(0, edge.from), endpoint(1, edge.to)];
        if reversed {
            endpoints.reverse();
        }
        let mut result =
            json!({ "id": name(edge.id), "sources": [endpoints[0]], "targets": [endpoints[1]] });
        let mut labels: Vec<_> = edge
            .label
            .iter()
            .map(|text| {
                if profile == PlacementProfile::PlantUml {
                    json!({
                        "id": center_label_id(edge.id),
                        "text": "X",
                        "width": text.size.width + 2.0 * plantuml::LABEL_MARGIN,
                        "height": text.size.height + 2.0 * plantuml::LABEL_MARGIN,
                    })
                } else {
                    label(text)
                }
            })
            .collect();
        if let Some(ends) = self.endpoint_labels.get(&edge.id).filter(|_| !edge.hidden) {
            for (end, text) in ends.iter().enumerate() {
                if let Some(text) = text {
                    let tail = (end == 0) != reversed;
                    let mut value = if profile == PlacementProfile::PlantUml {
                        json!({
                            "text": if tail { "1" } else { "2" },
                            "width": text.size.width,
                            "height": text.size.height,
                        })
                    } else {
                        label(text)
                    };
                    value["id"] = json!(endpoint_label_id(edge.id, end));
                    value["layoutOptions"]["elk.edgeLabels.placement"] =
                        json!(if tail { "TAIL" } else { "HEAD" });
                    labels.push(value);
                }
            }
        }
        if !labels.is_empty() {
            result["labels"] = json!(labels);
            if profile == PlacementProfile::PlantUml {
                result["layoutOptions"]["elk.edgeLabels.inline"] = json!(true);
            }
        }
        result
    }
}

fn configure_nodes(
    graph: &mut Value,
    options: LayoutOptions,
    port_label_gap: Size,
    simple_placement: bool,
    profile: PlacementProfile,
) {
    if let Some(spacing) = options.rank_spacing {
        graph["layoutOptions"]["elk.layered.spacing.nodeNodeBetweenLayers"] = json!(spacing);
    }
    if let Some(spacing) = options.node_spacing {
        graph["layoutOptions"]["elk.spacing.nodeNode"] = json!(spacing);
    }
    graph["layoutOptions"]["elk.spacing.labelPortHorizontal"] = json!(port_label_gap.width);
    graph["layoutOptions"]["elk.spacing.labelPortVertical"] = json!(port_label_gap.height);
    if simple_placement {
        graph["layoutOptions"]["elk.layered.nodePlacement.strategy"] = json!("SIMPLE");
    }
    if profile == PlacementProfile::Wide {
        graph["layoutOptions"]["elk.layered.layering.strategy"] = json!("LONGEST_PATH");
    }
    if let Some(children) = graph.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            configure_nodes(child, options, port_label_gap, simple_placement, profile);
        }
    }
}

struct Geometry<'a> {
    nodes: HashMap<&'a str, &'a Value>,
    ports: HashMap<&'a str, &'a Value>,
    edges: HashMap<&'a str, &'a Value>,
}

impl<'a> Geometry<'a> {
    fn read(input: &Input<'_>, data: &'a Value) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
        let graph = input.graph;
        let axis = input.axis;
        if graph.nodes.is_empty() {
            let size = Size {
                width: 32.0,
                height: 32.0,
            };
            return Ok(LayoutOutput {
                placement: PlacedGraph {
                    size,
                    ..PlacedGraph::default()
                },
                warnings: Vec::new(),
            });
        }
        let mut geometry = Self {
            nodes: HashMap::new(),
            ports: HashMap::new(),
            edges: HashMap::new(),
        };
        geometry.collect(data);
        let mut placement = PlacedGraph {
            size: size(data)?,
            ..PlacedGraph::default()
        };
        let mut interfaces = HashMap::new();
        for node in &graph.nodes {
            let native = lookup(&geometry.nodes, node.id)?;
            let bounds = rect(native)?;
            let mut cursor = bounds.origin.offset(Point {
                x: node.label_left_inset,
                y: LABEL_INSET,
            });
            let mut label_width =
                bounds.size.width - node.label_left_inset - node.label_right_inset();
            if node.interface_diameter.is_some() {
                interfaces.insert(node.id, bounds);
            }
            if node.glyph_size().is_some() {
                cursor = point(&native["labels"][0])?;
                label_width = node.label_size().width;
                cursor.x += (node.external_label_width() - label_width) / 2.0;
            }
            let labels = node
                .labels
                .iter()
                .map(|label| {
                    let origin = Point {
                        x: cursor.x + node.label_alignment.offset(label_width, label.size.width),
                        ..cursor
                    };
                    cursor.y += label.size.height;
                    origin
                })
                .collect();
            placement
                .nodes
                .insert(node.id, PlacedNode { bounds, labels });
        }
        let mut warnings = Vec::new();
        for port in &graph.ports {
            let native = lookup(&geometry.ports, port.id)?;
            let anchor = point(native)?;
            let owner = placement
                .nodes
                .get(&port.owner)
                .ok_or_else(|| LayoutIssue::new("Missing port owner"))?;
            if !on_side(anchor, owner.bounds, port.side.value) {
                report(
                    &mut warnings,
                    port.side.strength,
                    LayoutIssue::new("ELK did not honor the port side").at(&port.side.origin),
                )?;
            }
            let bounds = Rect {
                origin: anchor.offset(Point {
                    x: -port.size.width / 2.0,
                    y: -port.size.height / 2.0,
                }),
                size: port.size,
            };
            placement.ports.insert(
                port.id,
                PlacedPort {
                    bounds,
                    anchor,
                    label: point(&native["labels"][0])?,
                },
            );
        }
        for edge in &graph.edges {
            if let Some(hint) = &edge.direction {
                if !ordered(&placement, edge, hint.value)? {
                    report(
                        &mut warnings,
                        hint.strength,
                        LayoutIssue::new("ELK could not satisfy the directional constraint")
                            .at(&hint.origin),
                    )?;
                }
            }
            if edge.hidden {
                continue;
            }
            let native = lookup(&geometry.edges, edge.id)?;
            let mut route = orthogonal_route(route(native)?, axis);
            if input.reverses(edge) {
                route.reverse();
            }
            attach_port(&mut route[0], edge.from, &placement.ports)?;
            attach_port(
                route.last_mut().expect("route has a section"),
                edge.to,
                &placement.ports,
            )?;
            if let Some(bounds) = interfaces.get(&edge.from) {
                let endpoint = route[0];
                if let Some(&next) = route.iter().find(|&&point| point != endpoint) {
                    route[0] = interface_anchor(endpoint, next, *bounds);
                }
            }
            if let Some(bounds) = interfaces.get(&edge.to) {
                let last = route.len() - 1;
                let endpoint = route[last];
                if let Some(&previous) = route.iter().rev().find(|&&point| point != endpoint) {
                    route[last] = interface_anchor(endpoint, previous, *bounds);
                }
            }
            let label = edge
                .label
                .as_ref()
                .map(|_| {
                    let labels = &native["labels"];
                    let center = if input.mode == LayoutMode::PlantUmlComponent {
                        let id = center_label_id(edge.id);
                        array(labels).iter().find(|label| label["id"] == id)
                    } else {
                        None
                    };
                    point(center.unwrap_or(&labels[0]))
                })
                .transpose()?;
            if graph.endpoint_labels.contains_key(&edge.id) {
                let read = |end| {
                    let id = endpoint_label_id(edge.id, end);
                    native["labels"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .find(|label| label["id"].as_str() == Some(id.as_str()))
                        .map(point)
                        .transpose()
                };
                placement
                    .endpoint_labels
                    .insert(edge.id, [read(0)?, read(1)?]);
            }
            placement.edges.insert(edge.id, PlacedEdge { route, label });
        }
        for note in &graph.notes {
            let (id, leader) = note_ids(note.annotation);
            let Some(native) = geometry.nodes.get(id.as_str()) else {
                continue;
            };
            let edge = geometry
                .edges
                .get(leader.as_str())
                .ok_or_else(|| LayoutIssue::new("ELK omitted a note leader"))?;
            let mut leader = orthogonal_route(route(edge)?, axis);
            if note_precedes_target(note.side) {
                leader.reverse();
            }
            if let Some(bounds) = interfaces.get(&note.target) {
                let start = leader[0];
                if let Some(&next) = leader.iter().find(|&&point| point != start) {
                    leader[0] = interface_anchor(start, next, *bounds);
                }
            }
            placement.notes.insert(
                note.annotation,
                PlacedNote {
                    bounds: rect(native)?,
                    leader,
                },
            );
        }
        Ok(LayoutOutput {
            placement,
            warnings,
        })
    }

    fn collect(&mut self, data: &'a Value) {
        for child in array(&data["children"]) {
            if let Some(id) = child["id"].as_str() {
                self.nodes.insert(id, child);
            }
            self.collect(child);
        }
        for port in array(&data["ports"]) {
            if let Some(id) = port["id"].as_str() {
                self.ports.insert(id, port);
            }
        }
        for edge in array(&data["edges"]) {
            if let Some(id) = edge["id"].as_str() {
                self.edges.insert(id, edge);
            }
        }
    }
}

fn report(
    warnings: &mut Vec<LayoutIssue>,
    strength: Strength,
    issue: LayoutIssue,
) -> Result<(), LayoutIssue> {
    match strength {
        Strength::Required => Err(issue),
        Strength::Preference => {
            warnings.push(issue);
            Ok(())
        }
    }
}

fn array(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn lookup<'a>(values: &HashMap<&str, &'a Value>, id: Id) -> Result<&'a Value, LayoutIssue> {
    values
        .get(name(id).as_str())
        .copied()
        .ok_or_else(|| LayoutIssue::new(format!("ELK omitted occurrence {}", id.0)))
}

fn number(value: &Value, key: &str) -> Result<f64, LayoutIssue> {
    value[key]
        .as_f64()
        .filter(|number| number.is_finite())
        .ok_or_else(|| LayoutIssue::new(format!("ELK omitted or returned invalid {key}")))
}

fn point(value: &Value) -> Result<Point, LayoutIssue> {
    Ok(Point {
        x: number(value, "x")?,
        y: number(value, "y")?,
    })
}

fn size(value: &Value) -> Result<Size, LayoutIssue> {
    Ok(Size {
        width: number(value, "width")?,
        height: number(value, "height")?,
    })
}

fn rect(value: &Value) -> Result<Rect, LayoutIssue> {
    Ok(Rect {
        origin: point(value)?,
        size: size(value)?,
    })
}

const EPSILON: f64 = 0.00001;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < EPSILON
}

fn on_side(point: Point, bounds: Rect, side: Side) -> bool {
    let relative = Point {
        x: point.x - bounds.origin.x,
        y: point.y - bounds.origin.y,
    };
    let within = |value: f64, span| (-EPSILON..=span + EPSILON).contains(&value);
    match side {
        Side::North => close(relative.y, 0.0) && within(relative.x, bounds.size.width),
        Side::East => {
            close(relative.x, bounds.size.width) && within(relative.y, bounds.size.height)
        }
        Side::South => {
            close(relative.y, bounds.size.height) && within(relative.x, bounds.size.width)
        }
        Side::West => close(relative.x, 0.0) && within(relative.y, bounds.size.height),
    }
}

/// Preserve native bends and bridge gaps that ELK can leave between
/// compound boundaries in an otherwise orthogonal route.
fn orthogonal_route(points: Vec<Point>, axis: Axis) -> Vec<Point> {
    let mut route = Vec::with_capacity(points.len());
    route.push(points[0]);
    for pair in points.windows(2) {
        let from = pair[0];
        let to = pair[1];
        if !close(from.x, to.x) && !close(from.y, to.y) {
            match axis {
                Axis::Horizontal => {
                    let x = f64::midpoint(from.x, to.x);
                    route.extend([Point { x, y: from.y }, Point { x, y: to.y }]);
                }
                Axis::Vertical => {
                    let y = f64::midpoint(from.y, to.y);
                    route.extend([Point { x: from.x, y }, Point { x: to.x, y }]);
                }
            }
        }
        route.push(to);
    }
    route
}

/// Keep the terminal segment on the same axis and meet the circle rather
/// than the enclosing ELK rectangle.
fn interface_anchor(endpoint: Point, adjacent: Point, bounds: Rect) -> Point {
    let radius = bounds.size.width / 2.0;
    let center = bounds.origin.offset(Point {
        x: radius,
        y: radius,
    });
    let extent = |offset: f64| (radius * radius - offset * offset).max(0.0).sqrt();
    if (endpoint.x - adjacent.x).abs() >= (endpoint.y - adjacent.y).abs() {
        Point {
            x: center.x + extent(endpoint.y - center.y).copysign(endpoint.x - center.x),
            y: endpoint.y,
        }
    } else {
        Point {
            x: endpoint.x,
            y: center.y + extent(endpoint.x - center.x).copysign(endpoint.y - center.y),
        }
    }
}

fn attach_port(
    endpoint: &mut Point,
    id: Id,
    ports: &BTreeMap<Id, PlacedPort>,
) -> Result<(), LayoutIssue> {
    if let Some(port) = ports.get(&id) {
        if !close(endpoint.x, port.anchor.x) || !close(endpoint.y, port.anchor.y) {
            return Err(LayoutIssue::new(format!("ELK route missed port {}", id.0)));
        }
        *endpoint = port.anchor;
    }
    Ok(())
}

fn ordered(
    placement: &PlacedGraph,
    edge: &MeasuredEdge,
    direction: Direction,
) -> Result<bool, LayoutIssue> {
    let center = |id| {
        placement
            .ports
            .get(&id)
            .map(|port| port.anchor)
            .or_else(|| {
                placement.nodes.get(&id).map(|node| {
                    let bounds = node.bounds;
                    bounds.origin.offset(Point {
                        x: bounds.size.width / 2.0,
                        y: bounds.size.height / 2.0,
                    })
                })
            })
            .ok_or_else(|| LayoutIssue::new("Missing directional constraint endpoint"))
    };
    let from = center(edge.from)?;
    let to = center(edge.to)?;
    Ok(match direction {
        Direction::Left => to.x < from.x,
        Direction::Right => to.x > from.x,
        Direction::Up => to.y < from.y,
        Direction::Down => to.y > from.y,
    })
}

fn route(edge: &Value) -> Result<Vec<Point>, LayoutIssue> {
    let sections = array(&edge["sections"]);
    let mut current = sections
        .iter()
        .find(|section| array(&section["incomingSections"]).is_empty());
    let mut points = Vec::new();
    for _ in sections {
        let section =
            current.ok_or_else(|| LayoutIssue::new("ELK returned a disconnected route"))?;
        let start = point(&section["startPoint"])?;
        if let Some(previous) = points.last() {
            if *previous != start {
                return Err(LayoutIssue::new("ELK route sections do not meet"));
            }
        } else {
            points.push(start);
        }
        for bend in array(&section["bendPoints"]) {
            points.push(point(bend)?);
        }
        points.push(point(&section["endPoint"])?);
        current = match array(&section["outgoingSections"]) {
            [] => None,
            [next] => sections.iter().find(|candidate| candidate["id"] == *next),
            _ => {
                return Err(LayoutIssue::new(
                    "ELK returned a branching route for a binary edge",
                ))
            }
        };
    }
    if points.is_empty() || current.is_some() {
        return Err(LayoutIssue::new("ELK returned an incomplete route"));
    }
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plantuml_ranking_preserves_semantic_endpoint_labels() {
        let (from, to, id) = (Id(0), Id(1), Id(2));
        let size = Size {
            width: 40.0,
            height: 30.0,
        };
        let node = |id| MeasuredNode {
            id,
            parent: None,
            size,
            labels: Vec::new(),
            label_alignment: Default::default(),
            label_left_inset: LABEL_INSET,
            component_symbol: None,
            interface_diameter: None,
            external_glyph: None,
            caption_anchor: false,
        };
        let endpoint_label = |text: &str| MeasuredText {
            size: Size {
                width: 12.0,
                height: 10.0,
            },
            lines: vec![diagrs_graphics::TextLine {
                text: text.to_owned(),
                baseline: 8.0,
                width: 12.0,
                outline: Vec::new(),
            }],
            rich: Vec::new(),
            foreground_opacity: None,
        };
        let graph = MeasuredGraph {
            nodes: vec![node(from), node(to)],
            edges: vec![MeasuredEdge {
                id,
                from,
                to,
                hidden: false,
                no_rank: false,
                direction: None,
                track: Some(diagrs_structural::presentation::LinkTrack {
                    direction: Direction::Left,
                    min_ranks: 0,
                    short: true,
                }),
                label: None,
            }],
            endpoint_labels: BTreeMap::from([(
                id,
                [Some(endpoint_label("S")), Some(endpoint_label("T"))],
            )]),
            ..MeasuredGraph::default()
        };
        let mode = LayoutMode::PlantUmlComponent;
        let input = Input::new(&graph, mode.axis(&graph), mode);
        let options = LayoutOptions {
            rank_spacing: Some(100.0),
            node_spacing: Some(20.0),
        };
        let request = input.graph(options, PlacementProfile::PlantUml);
        let edge = &request["edges"][0];
        assert_eq!(edge["sources"][0], name(to));
        assert_eq!(edge["targets"][0], name(from));
        assert_eq!(edge["labels"][0]["id"], endpoint_label_id(id, 0));
        assert_eq!(edge["labels"][0]["text"], "2");
        assert_eq!(edge["labels"][1]["text"], "1");
        assert_eq!(edge["layoutOptions"]["elk.edgeLabels.inline"], true);
        assert_eq!(
            edge["labels"][0]["layoutOptions"]["elk.edgeLabels.placement"],
            "HEAD"
        );
        assert_eq!(edge["labels"][1]["id"], endpoint_label_id(id, 1));
        assert_eq!(
            edge["labels"][1]["layoutOptions"]["elk.edgeLabels.placement"],
            "TAIL"
        );

        let placed = read_graph(&input, request).unwrap().placement;
        let [source, target] = placed.endpoint_labels[&id];
        let route = &placed.edges[&id].route;
        assert!(
            source.unwrap().y > target.unwrap().y,
            "{source:?} {target:?}"
        );
        assert!(on_side(route[0], placed.nodes[&from].bounds, Side::North));
        assert!(on_side(
            *route.last().unwrap(),
            placed.nodes[&to].bounds,
            Side::South
        ));
    }

    #[test]
    fn rejects_a_projected_shaft_outside_the_viewport() {
        let mut placed = PlacedGraph {
            size: Size {
                width: 100.0,
                height: 100.0,
            },
            ..PlacedGraph::default()
        };
        let route = vec![Point { x: 98.0, y: 30.0 }, Point { x: 98.0, y: 80.0 }];
        placed
            .edges
            .insert(Id(0), PlacedEdge { route, label: None });
        assert!(shafts_fit_viewport(&placed));
        // A lane close to the right margin pushes an intermediate detour
        // outside even though both terminal points still fit.
        placed.edges.get_mut(&Id(0)).unwrap().route.splice(
            1..1,
            [Point { x: 104.0, y: 30.0 }, Point { x: 104.0, y: 80.0 }],
        );
        assert!(!shafts_fit_viewport(&placed));
    }
}
