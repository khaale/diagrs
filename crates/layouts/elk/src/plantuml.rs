use super::{
    add_reference_notes, compound_bounds_clear, dense_route_budget, name, read_graph, routing,
    shafts_fit_viewport, Elk, Id, Input, LayoutMode, MeasuredGraph, PlacedGraph, PlacementProfile,
    EPSILON,
};
use diagrs_graphics::{
    LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, MeasuredText,
    NoteTarget, Point, Rect, Size,
};
use diagrs_structural::presentation::Side;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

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

pub(super) fn leaf_label(size: Size) -> Value {
    // Java attaches an inside placeholder to measured entity-image boxes.
    // External glyph captions already have a separate, real layout label.
    json!({
        "text": "X",
        "width": size.width,
        "height": (size.height - 10.0).max(0.0),
        "layoutOptions": { "elk.nodeLabels.placement": "[INSIDE, V_CENTER, H_CENTER]" },
    })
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
    let labels = RelationLabel::measure(input.graph);
    if labels.is_empty() {
        return place_prepared(input, options, &labels);
    }

    // Feed the composite rectangle to the same shaft and label clearance
    // passes as an ordinary relation label. The presenter retains its
    // individual text and note measurements.
    let mut measured = input.graph.clone();
    for edge in &mut measured.edges {
        if let Some(label) = labels.get(&edge.id) {
            edge.label = Some(MeasuredText {
                size: label.bounds.size,
                lines: Vec::new(),
                rich: Vec::new(),
                foreground_opacity: None,
            });
        }
    }
    let prepared = Input::new(&measured, input.axis, input.mode);
    let reserved = place_prepared(&prepared, options, &labels).and_then(|mut result| {
        place_relation_notes(input.graph, &mut result.placement, &labels)?;
        Ok(result)
    });
    match reserved {
        Ok(result) => Ok(result),
        Err(reason) => {
            let mut result = place_prepared(input, options, &BTreeMap::new())?;
            result.warnings.push(LayoutIssue::new(format!(
                "ELK Component placement recovered with scene relation notes: {reason}"
            )));
            Ok(result)
        }
    }
}

fn place_prepared(
    input: &Input<'_>,
    options: LayoutOptions,
    labels: &BTreeMap<Id, RelationLabel>,
) -> Result<LayoutOutput<PlacedGraph>, String> {
    let graph = input.graph;
    let mut request = input.graph(options, PlacementProfile::PlantUml);
    contain_edges(input, &mut request, labels)?;
    add_reference_notes(graph, &mut request, PlacementProfile::PlantUml);
    let read = |request| {
        let mut result = read_graph(input, request).map_err(|issue| issue.message)?;
        for (&id, edge) in &mut result.placement.edges {
            if let Some(label) = edge.label.as_mut().filter(|_| !labels.contains_key(&id)) {
                label.x += LABEL_MARGIN;
                label.y += LABEL_MARGIN;
            }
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
    if !routing::repair_plantuml_shaft_clearance(graph, placed) {
        return Err("a relation could not clear its obstacles".into());
    }
    if !routing::repair_label_clearance(graph, placed)
        || !shafts_fit_viewport(placed)
        || !labels_fit_viewport(graph, placed)
    {
        return Err("a route or relation label could not fit".into());
    }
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

/// Match ELK's own edge containment. Connectable ports belong to their
/// nodes. Two ends on the same node are contained by that node's parent.
fn contain_edges(
    input: &Input<'_>,
    request: &mut Value,
    labels: &BTreeMap<Id, RelationLabel>,
) -> Result<(), String> {
    let graph = input.graph;
    let parents: HashMap<_, _> = graph.nodes.iter().map(|n| (n.id, n.parent)).collect();
    let port_owners: HashMap<_, _> = graph.ports.iter().map(|p| (p.id, p.owner)).collect();
    let parent = |id| parents.get(&id).copied().flatten();
    let node = |id| port_owners.get(&id).copied().unwrap_or(id);

    let mut by_owner: HashMap<String, Vec<Value>> = HashMap::new();
    let edges = request["edges"].as_array_mut().expect("ELK root edges");
    for (edge, mut value) in input.edges.iter().zip(std::mem::take(edges)) {
        if let Some(label) = labels.get(&edge.id) {
            // The reference merges relation notes without the standalone
            // center label margin. The measured composite already has room
            // for the diagram's own leader.
            value["labels"][0]["width"] = json!(label.bounds.size.width);
            value["labels"][0]["height"] = json!(label.bounds.size.height);
        }
        let [source, target] = [node(edge.from), node(edge.to)];
        let owner = if source == target {
            parent(source)
        } else {
            let source_ancestors: BTreeSet<_> =
                std::iter::successors(Some(source), |&id| parent(id)).collect();
            std::iter::successors(Some(target), |&id| parent(id))
                .find(|id| source_ancestors.contains(id))
        };
        let owner = owner.map_or_else(|| "root".to_owned(), name);
        by_owner.entry(owner).or_default().push(value);
    }

    fn attach_edges(node: &mut Value, by_owner: &mut HashMap<String, Vec<Value>>) {
        if let Some(edges) = node["id"].as_str().and_then(|id| by_owner.remove(id)) {
            node["edges"] = Value::Array(edges);
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for child in children {
                attach_edges(child, by_owner);
            }
        }
    }
    attach_edges(request, &mut by_owner);
    if !by_owner.is_empty() {
        return Err("a relation's containing group is missing from the ELK request".into());
    }
    Ok(())
}

fn envelope(a: Rect, b: Rect) -> Rect {
    let origin = Point {
        x: a.origin.x.min(b.origin.x),
        y: a.origin.y.min(b.origin.y),
    };
    Rect {
        origin,
        size: Size {
            width: routing::right(a).max(routing::right(b)) - origin.x,
            height: routing::bottom(a).max(routing::bottom(b)) - origin.y,
        },
    }
}

struct RelationNote {
    annotation: usize,
    side: &'static str,
    bounds: Rect,
}

struct RelationLabel {
    bounds: Rect,
    notes: Vec<RelationNote>,
}

impl RelationLabel {
    fn measure(graph: &MeasuredGraph) -> BTreeMap<Id, Self> {
        if graph.relation_notes.is_empty() {
            return BTreeMap::new();
        }
        let edges: HashMap<_, _> = graph.edges.iter().map(|edge| (edge.id, edge)).collect();
        let mut labels = BTreeMap::<Id, Self>::new();
        for note in &graph.relation_notes {
            let Some(edge) = edges.get(&note.target).filter(|edge| !edge.hidden) else {
                continue;
            };
            let Some(annotation) = graph.annotations.get(note.annotation) else {
                continue;
            };
            let anchor = Rect {
                origin: Point::default(),
                size: edge
                    .label
                    .as_ref()
                    .map_or_else(Size::default, |label| label.size),
            };
            let label = labels.entry(note.target).or_insert_with(|| Self {
                bounds: anchor,
                notes: Vec::new(),
            });
            let side = match note.side {
                Side::West => "left",
                Side::East => "right",
                Side::North => "top",
                Side::South => "bottom",
            };
            let earlier: Vec<_> = label.notes.iter().map(|note| note.bounds).collect();
            let bounds = annotation.note_bounds(anchor, side, &[], &earlier);
            label.bounds = envelope(label.bounds, bounds);
            label.notes.push(RelationNote {
                annotation: note.annotation,
                side,
                bounds,
            });
        }
        labels
    }
}

fn place_relation_notes(
    graph: &MeasuredGraph,
    placed: &mut PlacedGraph,
    labels: &BTreeMap<Id, RelationLabel>,
) -> Result<(), String> {
    let mut pending = Vec::new();
    for edge in &graph.edges {
        let Some(label) = labels.get(&edge.id) else {
            continue;
        };
        let geometry = placed
            .edges
            .get_mut(&edge.id)
            .expect("ELK placed the relation");
        let Some(origin) = geometry.label.take() else {
            return Err("ELK did not place the relation note envelope".into());
        };
        let offset = Point {
            x: origin.x - label.bounds.origin.x,
            y: origin.y - label.bounds.origin.y,
        };
        let text = edge.label.as_ref().map(|text| Rect {
            origin: offset,
            size: text.size,
        });
        geometry.label = text.map(|bounds| bounds.origin);
        let Some(anchor) = NoteTarget::relationship(edge.id, &geometry.route, text) else {
            return Err("a relation note's attachment was missing".into());
        };
        pending.extend(label.notes.iter().map(|note| {
            let bounds = Rect {
                origin: note.bounds.origin.offset(offset),
                size: note.bounds.size,
            };
            (edge.id, anchor.bounds, note, bounds)
        }));
    }

    let mut extent = Rect {
        origin: Point::default(),
        size: placed.size,
    };
    for (edge, anchor, note, reserved) in pending {
        let on_side = match note.side {
            "left" => routing::right(reserved) <= anchor.origin.x + EPSILON,
            "top" => routing::bottom(reserved) <= anchor.origin.y + EPSILON,
            "bottom" => reserved.origin.y + EPSILON >= routing::bottom(anchor),
            _ => reserved.origin.x + EPSILON >= routing::right(anchor),
        };
        // Layered positions the whole box. If an unlabeled note's box is on
        // the other side of its shaft, try the presenter's usual body location
        // beside the actual midpoint before giving up the envelope.
        let candidate = routing::place_relation_note(
            graph,
            placed,
            edge,
            anchor,
            note.side,
            on_side.then_some(reserved),
            note.annotation,
        );
        let Some(candidate) = candidate else {
            return Err("a relation note or its leader could not clear its obstacles".into());
        };
        extent = envelope(extent, candidate.scene_extent());
        placed.notes.insert(note.annotation, candidate);
    }
    placed.include_bounds(extent);
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use diagrs_structural::presentation::{MeasuredEdge, MeasuredNode, LABEL_INSET};

    #[test]
    fn component_request_contains_edges_and_keeps_source_order_and_label_metadata() {
        let size = Size {
            width: 40.0,
            height: 30.0,
        };
        let node = |id, parent: Option<usize>| MeasuredNode {
            id: Id(id),
            parent: parent.map(Id),
            size,
            labels: Vec::new(),
            label_alignment: Default::default(),
            label_left_inset: LABEL_INSET,
            component_symbol: None,
            interface_diameter: None,
            external_glyph: None,
            caption_anchor: false,
        };
        let edge = |id, from, to| MeasuredEdge {
            id: Id(id),
            from: Id(from),
            to: Id(to),
            hidden: false,
            no_rank: false,
            direction: None,
            track: None,
            label: None,
        };
        let mut graph = MeasuredGraph {
            nodes: vec![
                node(0, None),
                node(1, Some(0)),
                node(2, Some(1)),
                node(3, Some(1)),
                node(4, Some(0)),
                node(5, None),
                node(6, None),
                node(7, Some(6)),
                node(8, Some(6)),
            ],
            edges: vec![
                edge(12, 2, 3),
                edge(13, 3, 5),
                edge(14, 2, 4),
                edge(15, 2, 3),
                edge(16, 1, 3),
                edge(17, 7, 8),
                edge(18, 8, 8),
            ],
            ..Default::default()
        };
        graph.edges[0].label = Some(MeasuredText {
            size,
            lines: Vec::new(),
            rich: Vec::new(),
            foreground_opacity: None,
        });

        let mode = LayoutMode::PlantUmlComponent;
        let input = Input::new(&graph, mode.axis(&graph), mode);
        let mut request = input.graph(LayoutOptions::default(), PlacementProfile::PlantUml);
        contain_edges(&input, &mut request, &BTreeMap::new()).unwrap();

        let outer = &request["children"][0];
        let inner = &outer["children"][0];
        let detached = &request["children"][2];
        let assert_order = |node: &Value, expected: &[&str]| {
            let ids: Vec<_> = node["edges"]
                .as_array()
                .unwrap()
                .iter()
                .map(|edge| edge["id"].as_str().unwrap())
                .collect();
            assert_eq!(ids, expected);
        };
        assert_order(&request, &["o13"]);
        assert_order(outer, &["o14"]);
        assert_order(inner, &["o12", "o15", "o16"]);
        assert_order(detached, &["o17", "o18"]);

        let leaf = &inner["children"][0];
        assert_eq!(leaf["width"], size.width);
        assert_eq!(leaf["height"], size.height);
        assert_eq!(leaf["labels"][0]["height"], size.height - 10.0);
        assert_eq!(leaf["labels"][0]["text"], "X");

        let labeled = &inner["edges"][0];
        assert_eq!(labeled["sources"], json!(["o2"]));
        assert_eq!(labeled["targets"], json!(["o3"]));
        assert_eq!(labeled["labels"][0]["id"], "center-12");
        assert_eq!(labeled["labels"][0]["text"], "X");
        assert_eq!(labeled["labels"][0]["width"], size.width + 2.0);
        assert_eq!(labeled["layoutOptions"]["elk.edgeLabels.inline"], true);
        assert!(labeled["labels"][0].get("layoutOptions").is_none());
    }
}
