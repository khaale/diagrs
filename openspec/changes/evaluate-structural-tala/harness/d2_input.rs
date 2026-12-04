use d2_rs_tala as tala;
use diagrs::{
    PackageShape,
    graphics::{Color, Point},
    structural::{
        ElementKind, RelationKind, Symbol,
        presentation::{
            MeasuredEdge, MeasuredGraph, MeasuredNode, ModelObject, View, ViewEdge, ViewNode,
        },
    },
};

use tala::LabelPosition::*;

pub fn shape(node: &ViewNode, measured: &MeasuredNode) -> tala::ShapeKind {
    use tala::ShapeKind as Shape;
    if measured.interface_diameter.is_some() {
        return Shape::Circle;
    }
    match node.style.package_shape {
        Some(PackageShape::Cloud) => return Shape::Cloud,
        Some(PackageShape::Database) => return Shape::Cylinder,
        Some(PackageShape::Folder) => return Shape::Package,
        Some(_) => return Shape::Rectangle,
        None => {}
    }
    match node.kind {
        ElementKind::Symbol(Symbol::Database) => Shape::Cylinder,
        ElementKind::Symbol(Symbol::Queue) => Shape::Queue,
        ElementKind::Symbol(Symbol::Cloud) => Shape::Cloud,
        ElementKind::Symbol(Symbol::Folder) => Shape::Package,
        ElementKind::Symbol(Symbol::File) => Shape::Page,
        ElementKind::Symbol(Symbol::Hexagon) => Shape::Hexagon,
        ElementKind::Symbol(Symbol::UseCase | Symbol::UseCaseBusiness) => Shape::Oval,
        // The presenter clips against its own outline. In particular a
        // stick figure uses arm and caption anchors, unlike D2's person.
        _ => Shape::Rectangle,
    }
}

/// Transfer only geometry and paint known to the shared presenter. Keep
/// source-style validation and the reference's refinement gates intact.
pub fn node_style(graph: &mut tala::Graph, id: tala::NodeId, source: &ViewNode, view: &View) {
    let style = &source.style;
    let declared_width = style.stroke_width;
    let painted_width = if style.transparent_stroke || style.stroke_opacity == Some(0) {
        0.0
    } else {
        declared_width
    };
    graph.set_node_shape_stroke(id, painted_width.trunc() as i64, painted_width.fract());
    let link = view
        .association(source.id)
        .is_some_and(|association| match association.model {
            ModelObject::Element(id) => view.document.object_link(id).is_some(),
            _ => false,
        });
    let unpainted_body =
        (style.transparent_fill || style.fill_opacity == Some(0)) && painted_width == 0.0;
    let mut attributes = tala::D2ObjectValidation::default();
    let fractional = declared_width.fract() != 0.0;
    if fractional {
        // The visibility candidate reads this fallback spelling and declines
        // a fractional stroke. Its raw D2 validator requires integer bytes.
        graph.source_metadata_mut().objects.insert(
            id,
            tala::SourceObject {
                value: serde_json::json!({"attributes": {"style": {
                    "strokeWidth": {"value": declared_width.to_string()},
                }}}),
                references: Vec::new(),
            },
        );
    } else {
        attributes.attributes.style.insert(
            "stroke-width".into(),
            declared_width.to_string().into_bytes(),
        );
    }
    if let Some(radius) = style.corner_radius {
        attributes
            .attributes
            .style
            .insert("border-radius".into(), radius.to_string().into_bytes());
    }
    if style.shadow > 0.0 {
        attributes
            .attributes
            .style
            .insert("shadow".into(), b"true".to_vec());
    }
    let input = graph.node_mut(id).unwrap();
    // Go validates authored D2 stroke widths as integers. The native
    // rendered-width setter still carries the exact fractional diagrs width,
    // but that node cannot establish a complete D2 style inventory.
    if !fractional {
        input.d2_tala_attributes = Some(tala::D2TalaObjectAttributes {
            link,
            link_value: link,
            border_radius: style.corner_radius.is_some_and(|radius| radius != 0.0),
            style_beyond_font_size: declared_width != 2.0
                || style.shadow > 0.0
                || style.corner_radius.is_some()
                || style.diagonal_corner > 0.0
                || style.fill_end.is_some()
                || style.dash.is_some(),
            opaque_face: !style.transparent_fill && style.fill_opacity.unwrap_or(255) >= 252,
            unpainted_body,
            ..Default::default()
        });
    }
    if input.label_position != Unset {
        attributes.label_position = Some(input.label_position.d2_name().as_bytes().to_vec());
    }
    input.d2_authored_geometry = Some(Box::new(tala::D2AuthoredGeometry {
        object_id: input.external_id.as_bytes().to_vec(),
        attributes: Some(Box::new(attributes)),
        ..Default::default()
    }));
    graph.set_node_invisible(id, usably_invisible(source, unpainted_body));
}

fn usably_invisible(node: &ViewNode, unpainted: bool) -> bool {
    node.style.package_shape == Some(PackageShape::Unpainted)
        || (unpainted && node.labels.iter().all(String::is_empty) && node.rich_label.is_none())
}

pub fn stroke_width(view: &ViewEdge, measured: &MeasuredGraph) -> f64 {
    measured
        .edge_shaft_extents
        .get(&view.id)
        .map_or(view.stroke_width, |extent| 2.0 * extent)
}

fn color(Color(r, g, b): Color) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn edge_style(
    graph: &mut tala::Graph,
    id: tala::EdgeId,
    source: &ViewEdge,
    edge: &MeasuredEdge,
    measured: &MeasuredGraph,
) {
    let has_head = !source.transparent_head
        && source.head_opacity != Some(0)
        && (!source.transparent_stroke || source.head_color.is_some());
    let arrows = tala::EdgeArrows {
        source: has_head && source.kind == RelationKind::Bidirectional,
        target: has_head && source.kind != RelationKind::Link,
    };
    graph.set_edge_arrows(id, arrows);
    graph.set_edge_arrowheads(
        id,
        tala::EdgeArrowheads {
            source: arrows.source.then(|| "arrow".into()),
            target: arrows.target.then(|| "arrow".into()),
        },
    );
    let shaft_clear = source.transparent_stroke || source.stroke_opacity == Some(0);
    let endpoint_labels = measured.endpoint_labels.get(&edge.id);
    let declaration = |enabled, index: usize| {
        if enabled {
            Some("arrow".into())
        } else {
            endpoint_labels
                .and_then(|labels| labels[index].as_ref())
                .map(|_| String::new())
        }
    };
    graph.set_edge_arrowhead_declarations(
        id,
        tala::EdgeArrowheadDeclarations {
            source: declaration(arrows.source, 0),
            target: declaration(arrows.target, 1),
        },
    );
    let has_parallel_shaft = source
        .parallel_colors
        .iter()
        .enumerate()
        .any(|(index, _)| source.parallel_opacities.get(index).copied().flatten() != Some(0));
    let independent_paint = arrows.source
        || arrows.target
        || edge.label.is_some()
        || endpoint_labels.is_some_and(|labels| labels.iter().any(Option::is_some))
        || has_parallel_shaft;
    let stroke = if shaft_clear {
        "transparent".into()
    } else {
        color(source.stroke)
    };
    graph.set_edge_style(
        id,
        tala::EdgeStyle {
            stroke: Some(stroke),
            stroke_width: Some(stroke_width(source, measured).to_string()),
            opacity: source
                .stroke_opacity
                .filter(|alpha| *alpha != 0 || !independent_paint)
                .map(|alpha| (f64::from(alpha) / 255.0).to_string()),
            // D2 has a single dash multiplier. Keep exact diagrs pattern
            // identity for shared-shaft compatibility without inventing a ratio.
            stroke_dash: source.dash.map(|dash| format!("{}/{}", dash.ink, dash.gap)),
            font_color: Some(color(source.text)),
            font: source.font_name.clone(),
            italic: Some(source.italic.to_string()),
            ..Default::default()
        },
    );
    if shaft_clear && independent_paint {
        graph.tala_edge_invisible[id.0 as usize] = Some(false);
    }

    if let Some(labels) = endpoint_labels {
        let endpoint = |index: usize| {
            labels[index].as_ref().map(|label| tala::ArrowheadLabel {
                text: format!("occurrence-{}-end-{index}", edge.id.0),
                size: super::adapter::to_size(label.size),
                color: Some(color(source.text)),
            })
        };
        graph.set_edge_arrowhead_labels(
            id,
            tala::EdgeArrowheadLabels {
                source: endpoint(0),
                target: endpoint(1),
            },
        );
    }
}

/// ELK supplies an arbitrary absolute label origin. D2 has a route-relative
/// position and percentage. Compare route-relative projections and report
/// the residual. Keep the original label on an unselected edge at commit.
pub fn import_label(
    route: &[tala::Point],
    origin: Point,
    size: tala::Size,
    stroke: f64,
) -> Option<(tala::LabelPosition, f64, f64)> {
    let length = tala::route_label::length(route);
    if length <= 0.0 {
        return None;
    }
    let mut offset = 0.0;
    let mut best: Option<(tala::LabelPosition, f64, f64)> = None;
    for segment in route.windows(2) {
        let [a, b] = [segment[0], segment[1]];
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let distance = dx.hypot(dy);
        if distance == 0.0 {
            continue;
        }
        let center_x = origin.x + size.width / 2.0 - a.x;
        let center_y = origin.y + size.height / 2.0 - a.y;
        for (position, sign) in [
            (UnlockedMiddle, 0.0),
            (UnlockedTop, -1.0),
            (UnlockedBottom, 1.0),
        ] {
            let x = center_x + sign * dy / distance * (stroke / 2.0 + 5.0 + size.width / 2.0);
            let y = center_y - sign * dx / distance * (stroke / 2.0 + 5.0 + size.height / 2.0);
            let fraction = ((x * dx + y * dy) / (distance * distance)).clamp(0.0, 1.0);
            let percentage = (offset + distance * fraction) / length;
            if let Some(p) = tala::route_label::top_left(route, position, stroke, percentage, size)
            {
                let error = (p.x - origin.x).hypot(p.y - origin.y);
                if error.is_finite() && best.is_none_or(|(_, _, last)| error < last) {
                    best = Some((position, percentage, error));
                }
            }
        }
        offset += distance;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Fixture;

    #[test]
    fn paint_only_link_style_does_not_declare_a_navigation_link() {
        let mut fixture =
            Fixture::parse("fan.puml", include_str!("fixtures/fan.puml").into(), false).unwrap();
        let mut node = fixture.view.nodes[0].clone();
        node.style.hyperlink = Some(diagrs::rich_text::HyperlinkPaint {
            color: [0, 0, 255],
            opacity: None,
            underline_width: 1.0,
            underline_dash: None,
        });
        let mut graph = tala::Graph::default();
        let id = graph.add_node(tala::Node::new(
            "source",
            tala::Size {
                width: 30.0,
                height: 20.0,
            },
        ));
        node.style.transparent_stroke = true;
        node.style.stroke_width = 2.0;
        node.style.corner_radius = Some(6.0);
        node_style(&mut graph, id, &node, &fixture.view);
        let style = &graph
            .node(id)
            .unwrap()
            .d2_authored_geometry
            .as_ref()
            .unwrap()
            .attributes
            .as_ref()
            .unwrap()
            .attributes
            .style;
        assert_eq!(style["stroke-width"], b"2");
        assert_eq!(style["border-radius"], b"6");
        assert_eq!(graph.shape_stroke_width(id), 0.0);
        assert!(!graph.node(id).unwrap().d2_tala_attributes.unwrap().link);
        let ModelObject::Element(element) = fixture.view.association(node.id).unwrap().model else {
            panic!("expected an element");
        };
        fixture.view.document.object_links.push((
            element,
            diagrs::Hyperlink {
                destination: "https://example.test/".into(),
                label: None,
            },
        ));
        node_style(&mut graph, id, &node, &fixture.view);
        assert!(graph.node(id).unwrap().d2_tala_attributes.unwrap().link);
    }

    #[test]
    fn clear_shaft_retains_measured_endpoint_label_clearance() {
        let mut fixture = Fixture::parse(
            "styles.puml",
            include_str!("fixtures/styles.puml").into(),
            false,
        )
        .unwrap();
        let mut edge = fixture
            .measured
            .edges
            .iter()
            .find(|edge| edge.label.is_some())
            .unwrap()
            .clone();
        fixture
            .measured
            .endpoint_labels
            .insert(edge.id, [None, edge.label.take()]);
        let mut source = fixture
            .view
            .edges
            .iter()
            .find(|view| view.id == edge.id)
            .unwrap()
            .clone();
        source.transparent_stroke = true;
        source.transparent_head = true;
        source.stroke_opacity = Some(0);
        let mut graph = tala::Graph::default();
        let size = tala::Size {
            width: 30.0,
            height: 20.0,
        };
        let from = graph.add_node(tala::Node::new("from", size));
        let to = graph.add_node(tala::Node::new("to", size));
        let id = graph.add_edge(tala::Edge {
            source: from,
            target: to,
        });
        edge_style(&mut graph, id, &source, &edge, &fixture.measured);
        let style = graph.edge_style(id);
        assert_eq!(style.stroke.as_deref(), Some("transparent"));
        assert!(style.opacity.is_none());
        assert_eq!(graph.tala_edge_invisible[id.0 as usize], Some(false));
        assert_eq!(
            graph.edge_arrowhead_declarations(id).target.as_deref(),
            Some("")
        );
        let label = graph.edge_arrowhead_labels(id).target.unwrap();
        assert_eq!(
            label.size,
            super::super::adapter::to_size(
                fixture.measured.endpoint_labels[&edge.id][1]
                    .as_ref()
                    .unwrap()
                    .size
            )
        );
    }
}
