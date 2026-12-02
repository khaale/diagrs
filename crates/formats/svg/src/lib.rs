//! Vector export for the shared scene. Text uses pre-shaped glyph outlines.

use std::fmt::Write;

use base64::{engine::general_purpose::STANDARD, Engine};

use diagrs_core::rich_text::IconTint;
use diagrs_graphics::{
    Artifact, Color, ExportError, ExportOptions, Exporter, FragmentPaint, Item, Paint, PathCommand,
    PathFill, Point, Rect, RichFragment, Scene,
};

pub struct Svg;

impl Exporter for Svg {
    fn export(&self, scene: &Scene, options: &ExportOptions<'_>) -> Result<Artifact, ExportError> {
        options.validate()?;
        let width = scene.size.width;
        let height = scene.size.height;
        let scaled_width = width * options.scale;
        let scaled_height = height * options.scale;
        if ![scaled_width, scaled_height]
            .iter()
            .all(|n| n.is_finite() && *n > 0.0)
        {
            return Err(ExportError(
                "SVG dimensions must be finite and positive".into(),
            ));
        }
        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{scaled_width}" height="{scaled_height}" viewBox="0 0 {width} {height}">"#
        );
        paint(&mut svg, &scene.items, &mut 0);
        for line in &scene.lines {
            write!(
                svg,
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="black"/>"#,
                line.start.x, line.start.y, line.end.x, line.end.y
            )
            .unwrap();
        }
        svg.push_str("</svg>");
        Ok(Artifact {
            media_type: "image/svg+xml".into(),
            bytes: svg.into_bytes(),
        })
    }
}

fn paint(svg: &mut String, items: &[Item], clips: &mut usize) {
    for item in items {
        match &item.paint {
            Paint::Box {
                bounds,
                fill,
                stroke,
            } => {
                write!(
                    svg,
                    r#"<rect {} fill="{}" stroke="{}"/>"#,
                    rect(*bounds),
                    color(*fill),
                    color(*stroke)
                )
                .unwrap();
            }
            Paint::TranslucentBox {
                bounds,
                fill,
                opacity,
            } => {
                let opacity = f64::from(*opacity) / 255.0;
                write!(
                    svg,
                    r#"<rect {} fill="{}" fill-opacity="{opacity}"/>"#,
                    rect(*bounds),
                    color(*fill)
                )
                .unwrap();
            }
            Paint::Path {
                commands,
                fill,
                stroke,
            } => {
                let fill = fill.map(color).unwrap_or_else(|| "none".into());
                let stroke = stroke.map(color).unwrap_or_else(|| "none".into());
                write!(svg, r#"<path fill="{fill}" stroke="{stroke}" d=""#).unwrap();
                path(svg, commands);
                svg.push_str("\"/>");
            }
            Paint::StyledPath {
                commands,
                fill,
                stroke,
                stroke_opacity,
                dash,
            } => {
                let (fill, opacity) = match fill {
                    None => ("none".into(), None),
                    Some(PathFill::Solid(fill)) => (color(*fill), None),
                    Some(PathFill::SolidAlpha {
                        color: fill,
                        opacity,
                    }) => (color(*fill), Some(*opacity)),
                    Some(PathFill::Gradient {
                        start,
                        end,
                        direction,
                        start_opacity,
                        end_opacity,
                    }) => {
                        use diagrs_core::GradientDirection::*;
                        let (x1, y1, x2, y2) = match direction {
                            Down => (0, 0, 0, 100),
                            Right => (0, 50, 100, 50),
                            DownRight => (0, 0, 100, 100),
                            UpRight => (0, 100, 100, 0),
                        };
                        let id = *clips;
                        *clips += 1;
                        write!(svg, r#"<defs><linearGradient id="gradient{id}" x1="{x1}%" y1="{y1}%" x2="{x2}%" y2="{y2}%">"#).unwrap();
                        stop(svg, 0, *start, *start_opacity);
                        stop(svg, 100, *end, *end_opacity);
                        svg.push_str("</linearGradient></defs>");
                        (format!("url(#gradient{id})"), None)
                    }
                };
                write!(svg, r#"<path fill="{fill}""#).unwrap();
                if let Some(opacity) = opacity {
                    let opacity = f64::from(opacity) / 255.0;
                    write!(svg, r#" fill-opacity="{opacity}""#).unwrap();
                }
                if let Some((stroke, width)) = stroke {
                    write!(
                        svg,
                        r#" stroke="{}" stroke-width="{width}""#,
                        color(*stroke)
                    )
                    .unwrap();
                    if let Some(opacity) = stroke_opacity {
                        let opacity = f64::from(*opacity) / 255.0;
                        write!(svg, r#" stroke-opacity="{opacity}""#).unwrap();
                    }
                }
                if let Some(dash) = dash {
                    write!(svg, r#" stroke-dasharray="{} {}""#, dash.ink, dash.gap).unwrap();
                }
                svg.push_str(r#" d=""#);
                path(svg, commands);
                svg.push_str("\"/>");
            }
            Paint::Shadowed {
                offset,
                bounds,
                items,
            } => {
                let id = *clips;
                *clips += 1;
                // Keep the offset and opacity independent of the surface ink.
                write!(svg, r#"<defs><filter id="shadow{id}" filterUnits="userSpaceOnUse" {}><feGaussianBlur in="SourceAlpha" stdDeviation="2"/><feOffset dx="{offset}" dy="{offset}"/><feComponentTransfer><feFuncA type="linear" slope="0.4"/></feComponentTransfer><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs><g filter="url(#shadow{id})">"#, rect(*bounds)).unwrap();
                paint(svg, items, clips);
                svg.push_str("</g>");
            }
            Paint::Group {
                offset: Point { x, y },
                clip,
                items,
            } => {
                write!(svg, r#"<g transform="translate({x} {y})""#).unwrap();
                if let Some(clip) = clip {
                    let id = *clips;
                    *clips += 1;
                    write!(svg, r#" clip-path="url(#clip{id})"><defs><clipPath id="clip{id}"><rect {}/></clipPath></defs>"#, rect(*clip)).unwrap();
                } else {
                    svg.push('>');
                }
                paint(svg, items, clips);
                svg.push_str("</g>");
            }
            Paint::Link {
                destination,
                label,
                items,
            } => {
                let nested_at = items.iter().position(contain_inline_link);
                let allowed = open_link(svg, destination);
                if allowed {
                    if let Some(label) = label {
                        svg.push_str("<title>");
                        escape(svg, label, false);
                        svg.push_str("</title>");
                    }
                    link_regions(svg, items);
                }
                if let (Some(first), true) = (nested_at, allowed) {
                    // Keep the normal card silhouette inside its object anchor. Paint
                    // linked rich text above it, with the inline anchors as siblings.
                    paint(svg, &items[..first], clips);
                    svg.push_str("</a>");
                    paint(svg, &items[first..], clips);
                } else {
                    paint(svg, items, clips);
                    if allowed {
                        svg.push_str("</a>");
                    }
                }
            }
            Paint::Text {
                origin: Point { x, y },
                text,
                fill,
            } => {
                write!(
                    svg,
                    r#"<g transform="translate({x} {y})" fill="{}">"#,
                    color(*fill)
                )
                .unwrap();
                if text.rich.is_empty() {
                    for line in &text.lines {
                        glyphs(svg, line, text.foreground_opacity);
                    }
                } else {
                    svg.push_str(r#"<g pointer-events="none">"#);
                    for fragment in &text.rich {
                        rich(svg, fragment, *fill, text.foreground_opacity, clips);
                    }
                    svg.push_str("</g>");
                }
                svg.push_str("</g>");
            }
        }
    }
}

fn link_regions(svg: &mut String, items: &[Item]) {
    for item in items {
        match &item.paint {
            Paint::Text { origin, text, .. } => {
                write!(
                    svg,
                    r#"<rect {} fill="transparent" pointer-events="all"/>"#,
                    rect(Rect {
                        origin: *origin,
                        size: text.size
                    })
                )
                .unwrap();
            }
            Paint::Group {
                offset: Point { x, y },
                items,
                ..
            } => {
                write!(svg, r#"<g transform="translate({x} {y})">"#).unwrap();
                link_regions(svg, items);
                svg.push_str("</g>");
            }
            _ => {}
        }
    }
}

fn contain_inline_link(item: &Item) -> bool {
    match &item.paint {
        Paint::Text { text, .. } => text.rich.iter().any(|fragment| {
            fragment
                .link
                .as_ref()
                .is_some_and(|(target, _)| allowed_target(target))
        }),
        Paint::Group { items, .. } | Paint::Link { items, .. } => {
            items.iter().any(contain_inline_link)
        }
        _ => false,
    }
}

fn stop(svg: &mut String, offset: u8, fill: Color, opacity: Option<u8>) {
    write!(
        svg,
        r#"<stop offset="{offset}%" stop-color="{}""#,
        color(fill)
    )
    .unwrap();
    if let Some(opacity) = opacity {
        let opacity = f64::from(opacity) / 255.0;
        write!(svg, r#" stop-opacity="{opacity}""#).unwrap();
    }
    svg.push_str("/>");
}

fn allowed_target(destination: &str) -> bool {
    destination.starts_with("https://")
        && !destination
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\')
        && url::Url::parse(destination).is_ok_and(|url| {
            url.has_host() && url.username().is_empty() && url.password().is_none()
        })
}

fn open_link(svg: &mut String, destination: &str) -> bool {
    let allowed = allowed_target(destination);
    if allowed {
        svg.push_str("<a href=\"");
        escape(svg, destination, true);
        svg.push_str("\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" xlink:href=\"");
        escape(svg, destination, true);
        svg.push_str("\">");
    }
    allowed
}

fn glyphs(svg: &mut String, line: &diagrs_graphics::TextLine, opacity: Option<u8>) {
    svg.push_str("<g><title>");
    escape(svg, &line.text, false);
    svg.push_str("</title><path");
    paint_opacity(svg, "fill", opacity);
    svg.push_str(" d=\"");
    path(svg, &line.outline);
    svg.push_str("\"/></g>");
}

fn paint_opacity(svg: &mut String, channel: &str, opacity: Option<u8>) {
    if let Some(opacity) = opacity.filter(|opacity| *opacity != 255) {
        let opacity = f64::from(opacity) / 255.0;
        write!(svg, r#" {channel}-opacity="{opacity}""#).unwrap();
    }
}

fn rich(
    svg: &mut String,
    fragment: &RichFragment,
    inherited: Color,
    inherited_opacity: Option<u8>,
    ids: &mut usize,
) {
    let width = fragment.bounds.size.width;
    let height = fragment.bounds.size.height;
    let Point { x, y } = fragment.bounds.origin;
    let foreground = fragment.foreground.unwrap_or(inherited);
    let opacity = if fragment.foreground.is_some() {
        fragment.foreground_opacity
    } else {
        inherited_opacity
    };
    let linked = fragment
        .link
        .as_ref()
        .is_some_and(|(target, _)| open_link(svg, target));
    if let Some((_, Some(title))) = &fragment.link {
        svg.push_str("<title>");
        escape(svg, title, false);
        svg.push_str("</title>");
    }
    write!(
        svg,
        r#"<g transform="translate({x} {y})" fill="{}">"#,
        color(foreground)
    )
    .unwrap();
    if linked {
        // SVG hit testing includes the entire measured fragment, including whitespace.
        write!(
            svg,
            r#"<rect width="{width}" height="{height}" fill="transparent" pointer-events="all"/>"#
        )
        .unwrap();
    }
    match &fragment.paint {
        FragmentPaint::Text(line) => glyphs(svg, line, opacity),
        FragmentPaint::Fill(fill) => {
            write!(
                svg,
                r#"<rect width="{width}" height="{height}" fill="{}"/>"#,
                color(*fill)
            )
            .unwrap();
        }
        FragmentPaint::Stroke {
            commands,
            width,
            dash,
        } => {
            write!(
                svg,
                r#"<path fill="none" stroke="{}" stroke-width="{width}""#,
                color(foreground)
            )
            .unwrap();
            paint_opacity(svg, "stroke", opacity);
            if let Some(dash) = dash {
                write!(svg, r#" stroke-dasharray="{} {}""#, dash.ink, dash.gap).unwrap();
            }
            svg.push_str(r#" d=""#);
            path(svg, commands);
            svg.push_str("\"/>");
        }
        FragmentPaint::Sprite(sprite) => {
            let (cols, rows) = sprite.dimensions();
            let step_x = width / cols as f64;
            let step_y = height / rows as f64;
            let max = f64::from(sprite.levels() - 1);
            for (row, pixels) in sprite.rows().enumerate() {
                let mut column = 0;
                for run in pixels.chunk_by(|a, b| a == b) {
                    if run[0] > 0 {
                        let x = column as f64 * step_x;
                        let y = row as f64 * step_y;
                        let width = run.len() as f64 * step_x;
                        let opacity = f64::from(run[0]) / max;
                        write!(svg, r#"<rect x="{x}" y="{y}" width="{width}" height="{step_y}" opacity="{opacity}"/>"#).unwrap();
                    }
                    column += run.len();
                }
            }
        }
        FragmentPaint::Image(image, tint) => {
            let filter = match tint {
                IconTint::Original => String::new(),
                _ => {
                    let id = *ids;
                    *ids += 1;
                    let values = match tint {
                        IconTint::Grayscale => "type=\"saturate\" values=\"0\"".to_owned(),
                        _ => {
                            let Color(r, g, b) = match tint {
                                IconTint::Color(value) => (*value).into(),
                                _ => foreground,
                            };
                            let component = |value| f64::from(value) / 255.0;
                            format!(
                                "values=\"0 0 0 0 {} 0 0 0 0 {} 0 0 0 0 {} 0 0 0 1 0\"",
                                component(r),
                                component(g),
                                component(b)
                            )
                        }
                    };
                    write!(svg, r#"<defs><filter id="tint{id}" color-interpolation-filters="sRGB"><feColorMatrix {values}/></filter></defs>"#).unwrap();
                    format!(r#" filter="url(#tint{id})""#)
                }
            };
            write!(svg, r#"<image width="{width}" height="{height}"{filter} xmlns:xlink="http://www.w3.org/1999/xlink" xlink:href="data:{};base64,{}"/>"#, image.mime_type(), STANDARD.encode(image.bytes())).unwrap();
        }
    }
    svg.push_str("</g>");
    if linked {
        svg.push_str("</a>");
    }
}

fn rect(bounds: Rect) -> String {
    let Point { x, y } = bounds.origin;
    let width = bounds.size.width;
    let height = bounds.size.height;
    format!(r#"x="{x}" y="{y}" width="{width}" height="{height}""#)
}

fn color(Color(r, g, b): Color) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn path(output: &mut String, commands: &[PathCommand]) {
    for command in commands {
        let (op, points): (_, &[_]) = match *command {
            PathCommand::Move(p) => ('M', &[p]),
            PathCommand::Line(p) => ('L', &[p]),
            PathCommand::Quad(p, q) => ('Q', &[p, q]),
            PathCommand::Cubic(p, q, r) => ('C', &[p, q, r]),
            PathCommand::Close => ('Z', &[]),
        };
        output.push(op);
        for Point { x, y } in points {
            write!(output, "{x} {y} ").unwrap();
        }
    }
}

fn escape(output: &mut String, text: &str, attribute: bool) {
    for ch in text.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' if attribute => output.push_str("&quot;"),
            '\t'
            | '\n'
            | '\r'
            | '\u{20}'..='\u{d7ff}'
            | '\u{e000}'..='\u{fffd}'
            | '\u{10000}'..='\u{10ffff}' => output.push(ch),
            _ => output.push('\u{fffd}'),
        }
    }
}
