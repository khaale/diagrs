use super::{
    add_reference_notes, compound_bounds_clear, dense_route_budget, read_graph, routing,
    shafts_fit_viewport, Elk, Id, Input, LayoutMode, MeasuredGraph, PlacedGraph, PlacementProfile,
    EPSILON,
};
use diagrs_graphics::{LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput};
use serde_json::{json, Value};
use std::collections::BTreeMap;

// The reference adapter includes a one-pixel margin around a relation label.
pub(super) const LABEL_MARGIN: f64 = 1.0;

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
        let options = graph
            .conventional_layout
            .as_ref()
            .map_or(options, |layout| LayoutOptions {
                rank_spacing: options.rank_spacing.or_else(|| {
                    layout
                        .rank_spacing
                        .as_ref()
                        .map(|hint| f64::from(hint.value))
                }),
                node_spacing: options.node_spacing.or_else(|| {
                    layout
                        .node_spacing
                        .as_ref()
                        .map(|hint| f64::from(hint.value))
                }),
            });
        Elk::default().place_with_mode(graph, options, LayoutMode::PlantUmlComponent)
    }
}

pub(super) fn group_padding(header: f64, extra_right: f64) -> String {
    let top = header.max(25.0) + 15.0;
    let right = 15.0 + extra_right;
    format!("[top={top},left=15,bottom=15,right={right}]")
}

pub(super) fn place(
    input: &Input<'_>,
    options: LayoutOptions,
) -> Result<LayoutOutput<PlacedGraph>, String> {
    let graph = input.graph;
    let mut request = input.graph(options, PlacementProfile::PlantUml);
    add_reference_notes(graph, &mut request);
    let read = |request| {
        let mut result = read_graph(input, request).map_err(|issue| issue.message)?;
        for label in result
            .placement
            .edges
            .values_mut()
            .filter_map(|edge| edge.label.as_mut())
        {
            label.x += LABEL_MARGIN;
            label.y += LABEL_MARGIN;
        }
        Ok::<_, String>(result)
    };
    let mut candidate = read(request.clone())?;
    let deficits = heading_deficits(input, &candidate.placement);
    if !deficits.is_empty() {
        reserve_heading_width(input, &mut request, None, &deficits);
        candidate = read(request)?;
    }

    let placed = &mut candidate.placement;
    if !heading_deficits(input, placed).is_empty() || !compound_bounds_clear(graph, placed) {
        return Err("container bounds could not fit measured content".into());
    }
    if !dense_route_budget(placed) {
        // Keep the shared input policy even when optional routing would be costly.
        if routing::notes::native_sides_clear(graph, placed)
            && shafts_fit_viewport(placed)
            && labels_fit_viewport(graph, placed)
        {
            return Ok(candidate);
        }
        return Err("native routes, labels or notes could not fit".into());
    }

    routing::detour_endpoint_labels(graph, placed, true);
    let native = placed.clone();
    if !routing::repair_plantuml_shaft_clearance(graph, placed) {
        return Err("a relation could not clear its obstacles".into());
    }
    if !routing::repair_label_clearance(graph, placed)
        || !shafts_fit_viewport(placed)
        || !labels_fit_viewport(graph, placed)
    {
        return Err("a route or relation label could not fit".into());
    }
    routing::restore_heading_routes(graph, placed, &native);
    if !routing::notes::native_sides_clear(graph, placed)
        || !routing::note_leaders_clear(graph, placed)
    {
        let maximum_area = placed.size.width * placed.size.height * 1.5;
        if !routing::notes::place(graph, placed, false, maximum_area) {
            return Err("notes could not fit on their authored sides".into());
        }
    }
    Ok(candidate)
}

fn labels_fit_viewport(graph: &MeasuredGraph, placement: &PlacedGraph) -> bool {
    graph.edges.iter().filter(|edge| !edge.hidden).all(|edge| {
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
    for (child, node) in children
        .iter_mut()
        .zip(input.nodes.get(&parent).into_iter().flatten())
    {
        if let Some(missing) = deficits.get(&node.id) {
            // Reserve only the measured deficit in the next native placement.
            child["layoutOptions"]["elk.padding"] = json!(group_padding(
                node.header_height(),
                (missing + EPSILON).ceil()
            ));
        }
        reserve_heading_width(input, child, Some(node.id), deficits);
    }
}
