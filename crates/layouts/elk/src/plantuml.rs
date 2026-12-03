use super::{
    compound_bounds_clear, read_graph, routing, shafts_fit_viewport, Elk, Id, Input, LayoutMode,
    MeasuredGraph, PlacedGraph, PlacementProfile, EPSILON, LABEL_INSET,
};
use diagrs_graphics::{LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const MAX_NODES: usize = 16;
const MAX_EDGES: usize = 16;

/// Built-in ELK for explicitly selected PlantUML component layout.
pub struct PlantUml;

impl LayoutEngine<MeasuredGraph, PlacedGraph> for PlantUml {
    fn capabilities(&self) -> LayoutCapabilities {
        Elk::default().capabilities()
    }

    fn place(
        &self,
        graph: &MeasuredGraph,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
        let elk = Elk::default();
        let mode = LayoutMode::PlantUmlComponent;
        let baseline = elk.place_with_mode(graph, options, mode)?;
        let input = Input::new(graph, mode.axis(graph), mode);
        Ok(select(&input, elk.with_spacing_defaults(options), baseline))
    }
}

fn select(
    input: &Input<'_>,
    options: LayoutOptions,
    baseline: LayoutOutput<PlacedGraph>,
) -> LayoutOutput<PlacedGraph> {
    let graph = input.graph;
    if !input.simple_placement()
        || graph.nodes.len() > MAX_NODES
        || graph.edges.len() > MAX_EDGES
        || !graph.row_anchors.is_empty()
        || !graph.endpoint_labels.is_empty()
        || !graph.annotations.is_empty()
        || !graph.notes.is_empty()
        || !graph.note_lanes.is_empty()
        || !graph.compound_terminals.is_empty()
        || !graph.placement_links.is_empty()
        || graph
            .conventional_layout
            .as_ref()
            .is_some_and(|layout| layout.rank_spacing.is_some() || layout.node_spacing.is_some())
        || graph.edges.iter().any(|edge| edge.hidden || edge.no_rank)
        || !graph.edges.iter().any(|edge| edge.label.is_some())
    {
        return baseline;
    }

    let profile = PlacementProfile::PlantUml;
    let Ok(mut candidate) = read_graph(input, input.graph(options, profile)) else {
        return baseline;
    };
    let deficits = heading_deficits(input, &candidate.placement);
    if !deficits.is_empty() {
        let mut request = input.graph(options, profile);
        reserve_heading_width(input, &mut request, None, &deficits);
        let Ok(wider) = read_graph(input, request) else {
            return baseline;
        };
        candidate = wider;
    }

    let placed = &mut candidate.placement;
    if candidate
        .warnings
        .iter()
        .any(|issue| !baseline.warnings.contains(issue))
        || !heading_deficits(input, placed).is_empty()
        || !compound_bounds_clear(graph, placed)
    {
        return baseline;
    }

    // Keep clear ELK sections. Correct terminal glyph captions and repair only
    // the shafts and labels that conflict with visible scene geometry.
    routing::detour_endpoint_labels(graph, placed, true);
    if !routing::repair_plantuml_shaft_clearance(graph, placed)
        || !routing::repair_label_clearance(graph, placed)
        || !shafts_fit_viewport(placed)
        || !labels_fit_viewport(graph, placed)
    {
        return baseline;
    }

    let quality = routing::quality(placed);
    let previous = routing::quality(&baseline.placement);
    let size = placed.size;
    let original = baseline.placement.size;
    let fixed_heading = !heading_deficits(input, &baseline.placement).is_empty();
    if quality.crossings <= previous.crossings
        && quality.bends <= previous.bends
        && (!quality.contacts || previous.contacts)
        && (fixed_heading
            || (size.width * size.height <= original.width * original.height
                && (size.height < original.height || quality.better_than(previous))))
    {
        candidate
    } else {
        baseline
    }
}

fn labels_fit_viewport(graph: &MeasuredGraph, placement: &PlacedGraph) -> bool {
    graph.edges.iter().all(|edge| {
        edge.label.as_ref().is_none_or(|label| {
            placement.edges[&edge.id].label.is_some_and(|origin| {
                origin.x >= -EPSILON
                    && origin.y >= -EPSILON
                    && origin.x + label.size.width <= placement.size.width + EPSILON
                    && origin.y + label.size.height <= placement.size.height + EPSILON
            })
        })
    })
}

fn heading_deficits(input: &Input<'_>, placement: &PlacedGraph) -> BTreeMap<Id, f64> {
    input
        .graph
        .nodes
        .iter()
        .filter(|node| input.nodes.contains_key(&Some(node.id)))
        .filter_map(|node| {
            let missing = node.size.width - placement.nodes[&node.id].bounds.size.width;
            (missing > EPSILON).then_some((node.id, missing))
        })
        .collect()
}

fn reserve_heading_width(
    input: &Input<'_>,
    request: &mut Value,
    parent: Option<Id>,
    deficits: &BTreeMap<Id, f64>,
) {
    let Some(children) = request.get_mut("children").and_then(Value::as_array_mut) else {
        return;
    };
    for (child, node) in children.iter_mut().zip(&input.nodes[&parent]) {
        if let Some(missing) = deficits.get(&node.id) {
            // ELK compounds grow from their content and padding. Add only the
            // measured horizontal deficit and let ELK lay out the graph again.
            let top = node.header_height() + 2.0 * LABEL_INSET;
            let right = (10.0 + missing + EPSILON).ceil();
            child["layoutOptions"]["elk.padding"] =
                json!(format!("[top={top},left=10,bottom=10,right={right}]"));
        }
        reserve_heading_width(input, child, Some(node.id), deficits);
    }
}
