use std::fmt::Write;

use roxmltree::{Document, Node, ParsingOptions};
use svgtypes::{
    Color, NumberListParser, PathParser, PathSegment, TransformListParser, TransformListToken,
};

const NS: &str = "http://www.w3.org/2000/svg";
const INPUT_LIMIT: usize = 128 * 1024;
const MAX_SIDE: f64 = 1024.0;
const MAX_COORDINATE: f64 = 4096.0;

pub(super) fn canonical(bytes: &[u8]) -> Option<(String, u32, u32)> {
    if bytes.len() > INPUT_LIMIT {
        return None;
    }
    let text = std::str::from_utf8(bytes)
        .ok()?
        .trim_start_matches('\u{feff}');
    let document = Document::parse_with_options(
        text,
        ParsingOptions {
            nodes_limit: 512,
            ..Default::default()
        },
    )
    .ok()?;
    if document.descendants().any(|node| node.is_pi()) {
        return None;
    }
    let root = document.root_element();
    if !root.has_tag_name("svg") {
        return None;
    }
    let view_box = match root.attribute("viewBox") {
        Some(value) => {
            let values = number_list(value, 4)?;
            let [_, _, w, h] = values.as_slice() else {
                return None;
            };
            if *w < 1.0 || *h < 1.0 {
                return None;
            }
            Some((*w, *h))
        }
        None => None,
    };
    let side = |attribute, fallback| match root.attribute(attribute) {
        Some(value) => coordinate(value.strip_suffix("px").unwrap_or(value)),
        None => fallback,
    };
    let width = side("width", view_box.map(|(w, _)| w))?;
    let height = side("height", view_box.map(|(_, h)| h))?;
    if !(1.0..=MAX_SIDE).contains(&width) || !(1.0..=MAX_SIDE).contains(&height) {
        return None;
    }
    let mut svg = format!(r#"<svg xmlns="{NS}" width="{width}" height="{height}""#);
    write_node(root, &mut svg, 0, &mut 8192)?;
    Some((svg, width.ceil() as u32, height.ceil() as u32))
}

fn write_node(node: Node<'_, '_>, out: &mut String, depth: usize, units: &mut usize) -> Option<()> {
    let tag = node.tag_name();
    let name = tag.name();
    if depth > 12 || tag.namespace().is_some_and(|namespace| namespace != NS) {
        return None;
    }
    if depth > 0 {
        if !matches!(
            name,
            "g" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon"
        ) {
            return None;
        }
        write!(out, "<{name}").unwrap();
    }
    for attribute in node.attributes() {
        let (key, value) = (attribute.name(), attribute.value());
        if attribute.namespace().is_some() {
            return None;
        }
        if depth == 0 && matches!(key, "width" | "height") {
            continue;
        }
        validate_attribute(name, key, value, units)?;
        // The allowlist and parsers exclude XML metacharacters, including decoded entities.
        if value.contains(['&', '<', '>', '"', '\'']) {
            return None;
        }
        write!(out, " {key}=\"{value}\"").unwrap();
    }
    out.push('>');
    for child in node.children() {
        if child.is_element() {
            if !matches!(name, "svg" | "g") {
                return None;
            }
            write_node(child, out, depth + 1, units)?;
        } else if child.is_text() && child.text().is_some_and(|text| !text.trim().is_empty()) {
            return None;
        }
    }
    write!(out, "</{name}>").unwrap();
    Some(())
}

fn validate_attribute(tag: &str, key: &str, value: &str, units: &mut usize) -> Option<()> {
    match (tag, key) {
        ("svg", "viewBox") => {}
        ("path", "d") => {
            for segment in PathParser::from(value) {
                path_segment(segment.ok()?)?;
                *units = units.checked_sub(1)?;
            }
        }
        ("polygon" | "polyline", "points") => {
            let numbers = number_list(value, *units)?;
            if numbers.len() < 4 || numbers.len() % 2 != 0 {
                return None;
            }
            *units -= numbers.len();
        }
        ("rect", "x" | "y" | "width" | "height" | "rx" | "ry")
        | ("circle", "cx" | "cy" | "r")
        | ("ellipse", "cx" | "cy" | "rx" | "ry")
        | ("line", "x1" | "x2" | "y1" | "y2")
        | (_, "stroke-width") => {
            coordinate(value)?;
        }
        (_, "fill" | "stroke") => {
            if value != "none" {
                value.parse::<Color>().ok()?;
            }
        }
        (_, "opacity" | "fill-opacity" | "stroke-opacity") => {
            if !(0.0..=1.0).contains(&coordinate(value)?) {
                return None;
            }
        }
        (_, "fill-rule") if matches!(value, "nonzero" | "evenodd") => {}
        (_, "stroke-linecap") if matches!(value, "butt" | "round" | "square") => {}
        (_, "stroke-linejoin") if matches!(value, "miter" | "round" | "bevel") => {}
        (_, "transform") if tag != "svg" => {
            use TransformListToken::*;
            for (index, token) in TransformListParser::from(value).enumerate() {
                if index >= 12 {
                    return None;
                }
                match token.ok()? {
                    Translate { tx, ty } => {
                        bounded(tx)?;
                        bounded(ty)?;
                    }
                    Rotate { angle } => {
                        bounded(angle)?;
                    }
                    Scale { sx, sy } if sx.abs() <= 1.0 && sy.abs() <= 1.0 => {}
                    _ => return None,
                }
            }
        }
        _ => return None,
    }
    Some(())
}

fn path_segment(segment: PathSegment) -> Option<()> {
    use PathSegment::*;
    let coordinates: &[f64] = match segment {
        MoveTo { x, y, .. } | LineTo { x, y, .. } | SmoothQuadratic { x, y, .. } => &[x, y],
        HorizontalLineTo { x, .. } => &[x],
        VerticalLineTo { y, .. } => &[y],
        CurveTo {
            x1,
            y1,
            x2,
            y2,
            x,
            y,
            ..
        } => &[x1, y1, x2, y2, x, y],
        SmoothCurveTo { x2, y2, x, y, .. } => &[x2, y2, x, y],
        Quadratic { x1, y1, x, y, .. } => &[x1, y1, x, y],
        EllipticalArc {
            rx,
            ry,
            x_axis_rotation,
            x,
            y,
            ..
        } => &[rx, ry, x_axis_rotation, x, y],
        ClosePath { .. } => &[],
    };
    coordinates
        .iter()
        .all(|&value| bounded(value).is_some())
        .then_some(())
}

fn bounded(value: f64) -> Option<f64> {
    (value.abs() <= MAX_COORDINATE).then_some(value)
}

fn coordinate(value: &str) -> Option<f64> {
    bounded(value.trim().parse().ok()?)
}

fn number_list(value: &str, limit: usize) -> Option<Vec<f64>> {
    let mut numbers = Vec::new();
    for value in NumberListParser::from(value) {
        if numbers.len() == limit {
            return None;
        }
        numbers.push(bounded(value.ok()?)?);
    }
    Some(numbers)
}
