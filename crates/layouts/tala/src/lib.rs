#![cfg(all(feature = "native", not(target_arch = "wasm32")))]

mod appearance;

use std::collections::{BTreeMap, BTreeSet};

use d2_rs_tala as tala;
use diagrs_core::{Direction, Origin};
use diagrs_graphics::{
    LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, OccurrenceId, Point, Rect, Size,
    Strength,
};
use diagrs_structural::presentation::{
    MeasuredGraph, MeasuredNode, PlacedEdge, PlacedGraph, PlacedNode, INTERFACE_LABEL_GAP,
    LABEL_INSET,
};
use diagrs_structural::LabelAlignment;

/// Full TALA placement using a fixed candidate order and one worker.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tala;

impl LayoutEngine<MeasuredGraph, PlacedGraph> for Tala {
    fn place(
        &self,
        measured: &MeasuredGraph,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedGraph>, LayoutIssue> {
        options.validate(self.capabilities())?;
        check_constraints(measured)?;
        let direction = measured
            .orientation
            .as_ref()
            .map(|hint| hint.value)
            .or(measured.default_direction)
            .unwrap_or(Direction::Down);
        let mut graph = tala::Graph::with_direction(to_direction(direction));
        let ordered = depth_first(measured)?;
        let mut nodes = BTreeMap::new();
        let containers: BTreeSet<_> = ordered.iter().filter_map(|node| node.parent).collect();
        let entities = allocate_entities(ordered.iter().map(|node| node.id))?;
        for (node, entity) in ordered.into_iter().zip(entities) {
            let appearance = measured.node_appearance.get(&node.id);
            let name = occurrence_name(node.id);
            let mut input = tala::Node::new(name, to_size(node.glyph_size().unwrap_or(node.size)));
            input.parent = node.parent.map(|id| nodes[&id]);
            input.shape = appearance.map_or_else(
                || {
                    if node.interface_diameter.is_some() {
                        tala::ShapeKind::Circle
                    } else {
                        tala::ShapeKind::Rectangle
                    }
                },
                |appearance| appearance::shape(appearance, node),
            );
            let label = node.label_size();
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
            } else if label.height > 0.0 {
                let mut envelope = to_size(label);
                if containers.contains(&node.id) {
                    // TALA fits the frame around the label. The measured width
                    // includes the presenter’s text insets and package tab.
                    envelope.width = node.size.width.ceil();
                }
                input.label_size = Some(envelope);
                input.label_position = match node.label_alignment {
                    LabelAlignment::Left => tala::LabelPosition::InsideTopLeft,
                    LabelAlignment::Center => tala::LabelPosition::InsideTopCenter,
                    LabelAlignment::Right => tala::LabelPosition::InsideTopRight,
                };
            }
            if containers.contains(&node.id) {
                input.content_insets.top = node.header_height() + 2.0 * LABEL_INSET;
            } else {
                input.fixed_width = true;
                input.fixed_height = true;
            }
            let id = graph.add_node(input);
            graph.tala_id_overrides.resize(id.0 as usize + 1, None);
            graph.tala_id_overrides[id.0 as usize] = Some(entity);
            if let Some(appearance) = appearance {
                graph.set_node_label(id, &appearance.label);
                appearance::node_style(&mut graph, id, appearance);
            } else if node.size == Size::default() {
                graph.set_node_invisible(id, true);
                graph.node_mut(id).unwrap().d2_tala_attributes =
                    Some(tala::D2TalaObjectAttributes {
                        unpainted_body: true,
                        ..Default::default()
                    });
            }
            nodes.insert(node.id, id);
        }

        let mut warnings = Vec::new();
        for (subject, hints) in &measured.package_placement {
            let Some(id) = nodes.get(subject).copied() else {
                continue;
            };
            let node = graph.node_mut(id).unwrap();
            node.direction = hints
                .direction
                .as_ref()
                .map(|hint| to_direction(hint.value));
            if let Some(hint) = &hints.near {
                node.near = nodes.get(&hint.value).copied();
                if node.near.is_none() {
                    warnings
                        .push(LayoutIssue::new("TALA proximity target is hidden").at(&hint.origin));
                }
            }
            if let Some(position) = &hints.position {
                let [left, top] = position.value;
                if [left, top]
                    .into_iter()
                    .any(|coordinate| coordinate.unsigned_abs() > (1 << 53))
                {
                    return Err(LayoutIssue::new(
                        "Fixed package position exceeds exact layout coordinates",
                    )
                    .at(&position.origin));
                }
                node.locked_position = Some(tala::Point {
                    x: left as f64,
                    y: top as f64,
                });
                let key = node.external_id.as_bytes().to_vec();
                let authored = node.d2_authored_geometry.get_or_insert_with(|| {
                    Box::new(tala::D2AuthoredGeometry {
                        object_id: key,
                        ..Default::default()
                    })
                });
                authored.left = Some(left.to_string().into_bytes());
                authored.top = Some(top.to_string().into_bytes());
            }
        }

        let visible_edges: Vec<_> = measured.edges.iter().filter(|edge| !edge.hidden).collect();
        let entities = allocate_entities(visible_edges.iter().map(|edge| edge.id))?;
        let mut edges = BTreeMap::new();
        for (edge, entity) in visible_edges.iter().zip(entities) {
            let (Some(&source), Some(&target)) = (nodes.get(&edge.from), nodes.get(&edge.to))
            else {
                return Err(LayoutIssue::new(format!(
                    "Unsupported endpoint on edge {}",
                    edge.id.0
                )));
            };
            let id = graph.add_edge(tala::Edge { source, target });
            graph.tala_edge_ids[id.0 as usize] = Some(entity);
            let paint = measured.edge_appearance.get(&edge.id);
            if let Some(paint) = paint {
                appearance::edge_style(&mut graph, id, paint, edge, measured);
            }
            if let Some(label) = &edge.label {
                graph.set_edge_label(
                    id,
                    Some(tala::EdgeLabel {
                        text: paint
                            .and_then(|paint| paint.label.clone())
                            .unwrap_or_else(|| occurrence_name(edge.id)),
                        size: to_size(label.size),
                        position: tala::LabelPosition::Unset,
                        percentage: 0.5,
                    }),
                );
            }
            edges.insert(edge.id, id);
        }

        let output = tala::Engine
            .layout(
                &graph,
                &tala::LayoutOptions {
                    seeds: vec![1, 2, 3],
                    max_concurrency: 1,
                },
            )
            .map_err(|error| {
                let issue = LayoutIssue::new(error.to_string());
                match position_origin(&error, measured) {
                    Some(origin) => issue.at(origin),
                    None => issue,
                }
            })?;

        const TOLERANCE: f64 = 0.000001;
        let mut placement = PlacedGraph::default();
        for node in &measured.nodes {
            let bounds = output.boxes.get(&nodes[&node.id]).ok_or_else(|| {
                LayoutIssue::new(format!("TALA omitted occurrence {}", node.id.0))
            })?;
            let bounds = Rect {
                origin: to_point(bounds.origin),
                size: Size {
                    width: bounds.size.width,
                    height: bounds.size.height,
                },
            };
            let minimum = node.glyph_size().unwrap_or(node.size);
            let too_small = bounds.size.width + TOLERANCE < minimum.width
                || bounds.size.height + TOLERANCE < minimum.height;
            if !valid_rect(bounds) || too_small {
                return Err(LayoutIssue::new(format!(
                    "TALA failed to preserve measured size of occurrence {} ({:.3} × {:.3} from {:.3} × {:.3} px)",
                    node.id.0, bounds.size.width, bounds.size.height, minimum.width, minimum.height,
                )));
            }
            if let Some(position) = measured
                .package_placement
                .get(&node.id)
                .and_then(|hints| hints.position.as_ref())
            {
                let [left, top] = position.value;
                if bounds.origin.x != left as f64 || bounds.origin.y != top as f64 {
                    return Err(LayoutIssue::new(format!(
                        "TALA could not preserve fixed package position left={left} top={top}"
                    ))
                    .at(&position.origin));
                }
            }
            let placed = place_node(node, bounds);
            include(&mut placement.paint_bounds, bounds);
            for (origin, label) in placed.labels.iter().zip(&node.labels) {
                include(
                    &mut placement.paint_bounds,
                    Rect {
                        origin: *origin,
                        size: label.size,
                    },
                );
            }
            placement.nodes.insert(node.id, placed);
        }
        for node in &measured.nodes {
            if let Some(parent) = node.parent {
                let child = placement.nodes[&node.id].bounds;
                let outer = placement.nodes[&parent].bounds;
                if child.origin.x + TOLERANCE < outer.origin.x
                    || child.origin.y + TOLERANCE < outer.origin.y
                    || child.origin.x + child.size.width
                        > outer.origin.x + outer.size.width + TOLERANCE
                    || child.origin.y + child.size.height
                        > outer.origin.y + outer.size.height + TOLERANCE
                {
                    let issue = LayoutIssue::new(format!(
                        "TALA could not contain occurrence {} in package {}",
                        node.id.0, parent.0
                    ));
                    return Err(measured
                        .package_placement
                        .get(&node.id)
                        .and_then(|hints| hints.position.as_ref())
                        .map_or_else(|| issue.clone(), |hint| issue.clone().at(&hint.origin)));
                }
            }
        }
        for edge in visible_edges {
            let id = edges[&edge.id];
            let mut points = output
                .routes
                .get(&id)
                .cloned()
                .ok_or_else(|| LayoutIssue::new(format!("TALA omitted route {}", edge.id.0)))?;
            points.dedup();
            if points.len() < 2
                || !points
                    .iter()
                    .all(|point| point.x.is_finite() && point.y.is_finite())
            {
                return Err(LayoutIssue::new(format!(
                    "TALA returned an invalid route for edge {}",
                    edge.id.0
                )));
            }
            let label = if let Some(measured_label) = &edge.label {
                let label = output.edge_labels.get(&id).ok_or_else(|| {
                    LayoutIssue::new(format!("TALA omitted label for edge {}", edge.id.0))
                })?;
                let position = match label.position {
                    tala::LabelPosition::Unset => tala::LabelPosition::InsideMiddleCenter,
                    position => position,
                };
                let paint = measured.edge_appearance.get(&edge.id);
                let origin = tala::route_label::top_left(
                    &points,
                    position,
                    appearance::stroke_width(edge, paint, measured),
                    label.percentage,
                    label.size,
                )
                .map(to_point)
                .filter(|point| point.x.is_finite() && point.y.is_finite())
                .ok_or_else(|| {
                    LayoutIssue::new(format!(
                        "TALA returned an invalid label for edge {}",
                        edge.id.0
                    ))
                })?;
                include(
                    &mut placement.paint_bounds,
                    Rect {
                        origin,
                        size: measured_label.size,
                    },
                );
                Some(origin)
            } else {
                None
            };
            let route: Vec<_> = points.into_iter().map(to_point).collect();
            for point in &route {
                include(
                    &mut placement.paint_bounds,
                    Rect {
                        origin: *point,
                        size: Size::default(),
                    },
                );
            }
            placement.edges.insert(edge.id, PlacedEdge { route, label });
        }
        const MARGIN: f64 = 12.0;
        if let Some(bounds) = &mut placement.paint_bounds {
            bounds.origin.x -= MARGIN;
            bounds.origin.y -= MARGIN;
            bounds.size.width += 2.0 * MARGIN;
            bounds.size.height += 2.0 * MARGIN;
            placement.size = Size {
                width: (bounds.origin.x + bounds.size.width).max(1.0),
                height: (bounds.origin.y + bounds.size.height).max(1.0),
            };
        } else {
            placement.size = Size {
                width: 2.0 * MARGIN,
                height: 2.0 * MARGIN,
            };
        }

        warnings.extend(output.report.warnings.into_iter().map(LayoutIssue::new));
        for (condition, message) in [
            (
                measured.edges.iter().any(|edge| edge.hidden),
                "TALA does not use hidden edges for ranking",
            ),
            (
                measured
                    .edges
                    .iter()
                    .any(|edge| edge.direction.is_some() || edge.no_rank || edge.track.is_some()),
                "TALA does not apply per-edge direction, rank or track preferences",
            ),
            (
                !measured.compound_terminals.is_empty(),
                "TALA does not apply compound terminal preferences",
            ),
            (
                !measured.placement_links.is_empty(),
                "TALA does not apply packing links",
            ),
            (
                !measured.notes.is_empty() || !measured.relation_notes.is_empty(),
                "Notes use shared presenter placement without TALA routing clearance",
            ),
        ] {
            if condition {
                warnings.push(LayoutIssue::new(message));
            }
        }
        Ok(LayoutOutput {
            placement,
            warnings,
        })
    }
}

fn position_origin<'a>(
    error: &tala::LayoutError,
    measured: &'a MeasuredGraph,
) -> Option<&'a Origin> {
    let identity = match error {
        tala::LayoutError::D2IntegerAttributeRange {
            object, attribute, ..
        }
        | tala::LayoutError::D2InvalidIntegerAttribute {
            object, attribute, ..
        } if matches!(*attribute, "left" | "top") => std::str::from_utf8(object).ok()?,
        tala::LayoutError::InvalidPosition { object, .. } => object.rsplit('.').next()?,
        _ => return None,
    };
    let id = OccurrenceId(identity.strip_prefix("occurrence-")?.parse().ok()?);
    Some(
        &measured
            .package_placement
            .get(&id)?
            .position
            .as_ref()?
            .origin,
    )
}

fn check_constraints(graph: &MeasuredGraph) -> Result<(), LayoutIssue> {
    if let Some(diagnostic) = graph.package_layout_diagnostics.first() {
        let issue = LayoutIssue::new(&diagnostic.message);
        return Err(match &diagnostic.source {
            Some(span) => issue.at(&Origin::direct(span.clone())),
            None => issue,
        });
    }
    if let Some(port) = graph.ports.first() {
        return Err(
            LayoutIssue::new("TALA does not support exact port placement").at(&port.side.origin),
        );
    }
    for edge in graph.edges.iter().filter(|edge| !edge.hidden) {
        if graph
            .row_anchors
            .get(&edge.id)
            .is_some_and(|anchors| anchors.iter().any(Option::is_some))
        {
            return Err(LayoutIssue::new(format!(
                "TALA does not support exact member anchors on edge {}",
                edge.id.0
            )));
        }
        if let Some(hint) = edge
            .direction
            .as_ref()
            .filter(|hint| hint.strength == Strength::Required)
        {
            return Err(LayoutIssue::new(format!(
                "TALA does not support required side on edge {}",
                edge.id.0
            ))
            .at(&hint.origin));
        }
    }
    Ok(())
}

fn place_node(node: &MeasuredNode, bounds: Rect) -> PlacedNode {
    let labels = node.label_size();
    let (x, mut y, width) = if node.glyph_size().is_some() {
        (
            bounds.origin.x + (bounds.size.width - labels.width) / 2.0,
            bounds.origin.y + bounds.size.height + INTERFACE_LABEL_GAP,
            labels.width,
        )
    } else {
        (
            bounds.origin.x + node.label_left_inset,
            bounds.origin.y + LABEL_INSET,
            bounds.size.width - node.label_left_inset - node.label_right_inset(),
        )
    };
    let labels = node
        .labels
        .iter()
        .map(|label| {
            let origin = Point {
                x: x + node.label_alignment.offset(width, label.size.width),
                y,
            };
            y += label.size.height;
            origin
        })
        .collect();
    PlacedNode { bounds, labels }
}

fn valid_rect(bounds: Rect) -> bool {
    [
        bounds.origin.x,
        bounds.origin.y,
        bounds.size.width,
        bounds.size.height,
    ]
    .into_iter()
    .all(f64::is_finite)
        && bounds.size.width >= 0.0
        && bounds.size.height >= 0.0
}

fn include(extent: &mut Option<Rect>, bounds: Rect) {
    *extent = Some(extent.map_or(bounds, |existing| {
        let left = existing.origin.x.min(bounds.origin.x);
        let top = existing.origin.y.min(bounds.origin.y);
        let right =
            (existing.origin.x + existing.size.width).max(bounds.origin.x + bounds.size.width);
        let bottom =
            (existing.origin.y + existing.size.height).max(bounds.origin.y + bounds.size.height);
        Rect {
            origin: Point { x: left, y: top },
            size: Size {
                width: right - left,
                height: bottom - top,
            },
        }
    }));
}

fn to_direction(direction: Direction) -> tala::Direction {
    match direction {
        Direction::Up => tala::Direction::Up,
        Direction::Down => tala::Direction::Down,
        Direction::Left => tala::Direction::Left,
        Direction::Right => tala::Direction::Right,
    }
}

fn to_size(size: Size) -> tala::Size {
    tala::Size {
        width: size.width,
        height: size.height,
    }
}

fn to_point(point: tala::Point) -> Point {
    Point {
        x: point.x,
        y: point.y,
    }
}

fn depth_first(graph: &MeasuredGraph) -> Result<Vec<&MeasuredNode>, LayoutIssue> {
    let mut children = BTreeMap::<Option<OccurrenceId>, Vec<&MeasuredNode>>::new();
    for node in &graph.nodes {
        children.entry(node.parent).or_default().push(node);
    }
    let mut stack = children.remove(&None).unwrap_or_default();
    stack.reverse();
    let mut ordered = Vec::with_capacity(graph.nodes.len());
    while let Some(node) = stack.pop() {
        ordered.push(node);
        if let Some(children) = children.remove(&Some(node.id)) {
            stack.extend(children.into_iter().rev());
        }
    }
    if ordered.len() != graph.nodes.len() {
        return Err(LayoutIssue::new("Invalid measured containment tree"));
    }
    Ok(ordered)
}

fn occurrence_name(id: OccurrenceId) -> String {
    format!("occurrence-{}", id.0)
}

fn allocate_entities(ids: impl Iterator<Item = OccurrenceId>) -> Result<Vec<i64>, LayoutIssue> {
    let names = ids.map(occurrence_name).collect::<Vec<_>>();
    let bytes = names.iter().map(String::as_bytes).collect::<Vec<_>>();
    tala::identity::allocate(&bytes)
        .map_err(|index| LayoutIssue::new(format!("Duplicate {}", names[index])))
}
