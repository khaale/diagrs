use d2_rs_tala as tala;
use diagrs_core::PackageShape;
use diagrs_graphics::Color;
use diagrs_structural::{
    presentation::{EdgeAppearance, MeasuredEdge, MeasuredGraph, MeasuredNode, NodeAppearance},
    ElementKind, RelationKind, Symbol,
};

use tala::LabelPosition::*;

pub fn shape(node: &NodeAppearance, measured: &MeasuredNode) -> tala::ShapeKind {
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
pub fn node_style(graph: &mut tala::Graph, id: tala::NodeId, source: &NodeAppearance) {
    let style = &source.style;
    let declared_width = style.stroke_width;
    let painted_width = if style.transparent_stroke || style.stroke_opacity == Some(0) {
        0.0
    } else {
        declared_width
    };
    graph.set_node_shape_stroke(id, painted_width.trunc() as i64, painted_width.fract());
    let link = source.has_link;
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

fn usably_invisible(node: &NodeAppearance, unpainted: bool) -> bool {
    node.style.package_shape == Some(PackageShape::Unpainted)
        || (unpainted && node.label.is_empty() && !node.has_rich_label)
}

pub fn stroke_width(
    edge: &MeasuredEdge,
    view: Option<&EdgeAppearance>,
    measured: &MeasuredGraph,
) -> f64 {
    measured.edge_shaft_extents.get(&edge.id).map_or_else(
        || view.map_or(2.0, |view| view.stroke_width),
        |extent| 2.0 * extent,
    )
}

fn color(Color(r, g, b): Color) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn edge_style(
    graph: &mut tala::Graph,
    id: tala::EdgeId,
    source: &EdgeAppearance,
    edge: &MeasuredEdge,
    measured: &MeasuredGraph,
) {
    let arrows = tala::EdgeArrows {
        source: source.head_visible && source.kind == RelationKind::Bidirectional,
        target: source.head_visible && source.kind != RelationKind::Link,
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
    let independent_paint = arrows.source
        || arrows.target
        || edge.label.is_some()
        || endpoint_labels.is_some_and(|labels| labels.iter().any(Option::is_some))
        || source.has_parallel_shaft;
    let stroke = if shaft_clear {
        "transparent".into()
    } else {
        color(source.stroke)
    };
    graph.set_edge_style(
        id,
        tala::EdgeStyle {
            stroke: Some(stroke),
            stroke_width: Some(stroke_width(edge, Some(source), measured).to_string()),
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
                size: super::to_size(label.size),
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
