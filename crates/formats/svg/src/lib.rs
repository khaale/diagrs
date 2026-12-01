//! Vector export for the shared scene. Text uses pre-shaped glyph outlines.

use std::fmt::Write;

use diagrs_graphics::{
    Artifact, Color, ExportError, ExportOptions, Exporter, Item, Paint, PathCommand, Point, Rect,
    Scene,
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
                let allowed = destination.strip_prefix("https://").is_some_and(|rest| {
                    !rest.is_empty()
                        && !rest.starts_with(['/', '?', '#'])
                        && !destination
                            .chars()
                            .any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\')
                });
                if allowed {
                    svg.push_str("<a href=\"");
                    escape(svg, destination, true);
                    // SVG 1.1 rasterizers still use the XLink spelling.
                    svg.push_str("\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" xlink:href=\"");
                    escape(svg, destination, true);
                    svg.push_str("\">");
                    if let Some(label) = label {
                        svg.push_str("<title>");
                        escape(svg, label, false);
                        svg.push_str("</title>");
                    }
                }
                paint(svg, items, clips);
                if allowed {
                    svg.push_str("</a>");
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
                for line in &text.lines {
                    svg.push_str("<g><title>");
                    escape(svg, &line.text, false);
                    svg.push_str("</title><path d=\"");
                    path(svg, &line.outline);
                    svg.push_str("\"/></g>");
                }
                svg.push_str("</g>");
            }
        }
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
