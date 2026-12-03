pub(crate) mod connector;

use diagrs_core::{
    CanvasDecoration, DashPattern, Diagnostic, DiagnosticKind, ElementStyle, GradientDirection,
    GradientStop, Insets, Origin, PackageShape, StyleProperty, Styled,
};

use crate::ast::{shared::Command, Ast, NodeKind};

pub(crate) fn canvas(
    rules: &[StyleProperty],
    diagram: &str,
) -> (Option<Styled<[u8; 3]>>, CanvasDecoration) {
    let style = resolve(rules, diagram, "canvas", &[]);
    (
        style.fill,
        CanvasDecoration {
            gradient: style.fill_end,
            transparent: style.transparent_fill,
            opacity: style.fill_opacity,
        },
    )
}

pub(crate) fn rules(ast: &Ast) -> Vec<StyleProperty> {
    ast.nodes()
        .iter()
        .filter_map(|node| {
            let (selectors, name, value) = match &node.kind {
                NodeKind::StyleProperty {
                    selectors,
                    name,
                    value,
                } => (selectors.clone(), name.clone(), value.clone()),
                NodeKind::Shared(Command::SkinParam { scope, name, value }) => (
                    vec!["skinparam".to_owned(), scope.clone()],
                    name.clone(),
                    value.clone(),
                ),
                _ => return None,
            };
            Some(StyleProperty {
                selectors,
                name,
                value,
                origin: ast.expanded.origin(&node.span).unwrap().clone(),
            })
        })
        .collect()
}

/// Apply legacy parameters and style signatures independently per property.
pub(crate) fn resolve(
    rules: &[StyleProperty],
    diagram: &str,
    kind: &str,
    roles: &[String],
) -> ElementStyle {
    let base = resolve_role(rules, diagram, kind, roles);
    if kind != "package" || diagram != "componentdiagram" {
        return base;
    }
    let role = match base.package_shape.as_ref().map(|shape| shape.value) {
        Some(PackageShape::Frame) => "group frame",
        Some(PackageShape::Rectangle) => "group rectangle",
        Some(PackageShape::Node) => "group node",
        Some(PackageShape::Cloud) => "group cloud",
        Some(PackageShape::Database) => "group database",
        Some(PackageShape::Card) => "group card",
        _ => return base,
    };
    let mut result = resolve_role(rules, diagram, role, roles);
    result.package_shape = base.package_shape;
    result
}

/// Description symbols draw their surface from the title signature. An aliased
/// leaf displays its description in the ordinary symbol font.
pub(crate) fn description_style(
    rules: &[StyleProperty],
    kind: &str,
    roles: &[String],
    aliased: bool,
    compound: bool,
) -> (ElementStyle, Option<diagrs_structural::LabelAlignment>) {
    let diagram = "componentdiagram";
    if kind == "port" {
        return (
            resolve(rules, diagram, kind, roles),
            component_label_alignment(rules, kind, roles),
        );
    }
    // Empty packages are description symbols in Java. The packageStyle
    // setting selects the enclosure of a populated package only.
    let base = if kind == "package" && !compound {
        resolve_role(rules, diagram, kind, roles)
    } else {
        resolve(rules, diagram, kind, roles)
    };
    let symbol = match base.package_shape.as_ref().map(|shape| shape.value) {
        Some(PackageShape::Frame) => "frame",
        Some(PackageShape::Rectangle) => "rectangle",
        Some(PackageShape::Node) => "node",
        Some(PackageShape::Cloud) => "cloud",
        Some(PackageShape::Database) => "database",
        Some(PackageShape::Card) => "card",
        _ => kind,
    };
    let title_role = if compound && symbol != "package" {
        format!("{symbol} composite title")
    } else {
        format!("{symbol} title")
    };
    let title = resolve_role(rules, diagram, &title_role, roles);
    let alignment = component_label_alignment(rules, &title_role, roles);
    let mut surface = if kind == "package" {
        base.clone()
    } else if compound {
        resolve_role(rules, diagram, &format!("group {kind}"), roles)
    } else {
        title.clone()
    };
    let label = if aliased && !compound && kind != "package" {
        &base
    } else {
        &title
    };
    copy_label_style(&mut surface, label);
    surface.wrap_width = base.wrap_width.clone();
    if !compound && kind != "package" {
        surface.minimum_width = label.minimum_width.clone();
    }
    (surface, alignment)
}

pub(crate) fn copy_label_style(surface: &mut ElementStyle, label: &ElementStyle) {
    surface.text = label.text.clone();
    surface.text_opacity = label.text_opacity.clone();
    surface.font_name = label.font_name.clone();
    surface.font_size = label.font_size.clone();
    surface.font_emphasis = label.font_emphasis.clone();
    surface.hyperlink_color = label.hyperlink_color.clone();
    surface.hyperlink_opacity = label.hyperlink_opacity.clone();
    surface.hyperlink_underline_width = label.hyperlink_underline_width.clone();
    surface.hyperlink_underline_dash = label.hyperlink_underline_dash.clone();
}

fn resolve_role(
    rules: &[StyleProperty],
    diagram: &str,
    kind: &str,
    roles: &[String],
) -> ElementStyle {
    let mut result = ElementStyle::default();
    let mut fill = None;
    let mut head = None;
    let mut text = None;
    let mut hyperlink = None;
    let mut stereotype_text = None;
    let mut stroke = None;
    let mut priorities = [None; 26];
    for rule in rules {
        let Some((specificity, name)) = matches(rule, diagram, kind, roles) else {
            continue;
        };
        let priority = specificity;
        match name.as_str() {
            "backgroundcolor" => apply(&mut fill, &mut priorities[0], priority, rule, background),
            "linecolor" | "bordercolor" | "color" if kind == "arrow" || name != "color" => {
                apply(&mut stroke, &mut priorities[1], priority, rule, |value| {
                    if value
                        .trim_start_matches('#')
                        .eq_ignore_ascii_case("transparent")
                    {
                        Some(None)
                    } else {
                        paint_color(value).map(Some)
                    }
                })
            }
            "headcolor" if kind == "arrow" => {
                apply(&mut head, &mut priorities[14], priority, rule, |value| {
                    if value
                        .trim_start_matches('#')
                        .eq_ignore_ascii_case("transparent")
                    {
                        Some(None)
                    } else {
                        paint_color(value).map(Some)
                    }
                })
            }
            "linethickness" | "borderthickness" | "thickness" => apply(
                &mut result.stroke_width,
                &mut priorities[7],
                priority,
                rule,
                |value| {
                    value
                        .parse::<f64>()
                        .ok()
                        .filter(|value| value.is_finite() && *value >= 0.0)
                },
            ),
            "hyperlinkcolor" => apply(
                &mut hyperlink,
                &mut priorities[15],
                priority,
                rule,
                ink_color,
            ),
            "hyperlinkunderlinethickness" => apply(
                &mut result.hyperlink_underline_width,
                &mut priorities[16],
                priority,
                rule,
                |value| match value.to_ascii_lowercase().as_str() {
                    "true" => Some(1.0),
                    "false" => Some(0.0),
                    _ => value
                        .parse::<f64>()
                        .ok()
                        .filter(|value| value.is_finite() && *value >= 0.0),
                },
            ),
            "hyperlinkunderlinestyle" => apply(
                &mut result.hyperlink_underline_dash,
                &mut priorities[17],
                priority,
                rule,
                dash,
            ),
            "fontcolor" => apply(&mut text, &mut priorities[2], priority, rule, ink_color),
            "fontname" => apply(
                &mut result.font_name,
                &mut priorities[13],
                priority,
                rule,
                |value| {
                    let value = value.trim_matches('"');
                    (!value.is_empty()).then(|| value.to_owned())
                },
            ),
            "fontsize" => apply(
                &mut result.font_size,
                &mut priorities[3],
                priority,
                rule,
                font_size,
            ),
            "linestyle" => apply(
                &mut result.dash,
                &mut priorities[8],
                priority,
                rule,
                |value| {
                    if rule.selectors.first().is_some_and(|s| s == "skinparam") {
                        let legacy = match value.to_ascii_lowercase().as_str() {
                            "dashed" => Some(DashPattern::DASHED),
                            "dotted" => Some(DashPattern { ink: 1.0, gap: 1.0 }),
                            _ => None,
                        };
                        if let Some(pattern) = legacy {
                            return Some(Some(pattern));
                        }
                    }
                    dash(value)
                },
            ),
            "maximumwidth" | "wrapwidth" if kind != "arrow" => apply(
                &mut result.wrap_width,
                &mut priorities[9],
                priority,
                rule,
                wrap_width,
            ),
            "maxmessagesize" if diagram == "sequencediagram" && kind == "arrow" => apply(
                &mut result.wrap_width,
                &mut priorities[9],
                priority,
                rule,
                wrap_width,
            ),
            "minimumwidth" => apply(
                &mut result.minimum_width,
                &mut priorities[10],
                priority,
                rule,
                |value| {
                    value
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .map(|v| v.max(0.0))
                },
            ),
            "fontstyle" => apply(
                &mut result.font_emphasis,
                &mut priorities[11],
                priority,
                rule,
                |value| {
                    let value = value.to_ascii_lowercase();
                    let emphasis = (value.contains("bold"), value.contains("italic"));
                    (emphasis.0 || emphasis.1 || matches!(value.as_str(), "plain" | "normal"))
                        .then_some(emphasis)
                },
            ),
            "packagestyle" if kind == "package" => apply(
                &mut result.package_shape,
                &mut priorities[12],
                priority,
                rule,
                |value| match value.to_ascii_lowercase().as_str() {
                    "frame" => Some(PackageShape::Frame),
                    "rectangle" | "rect" => Some(PackageShape::Rectangle),
                    "node" => Some(PackageShape::Node),
                    "cloud" => Some(PackageShape::Cloud),
                    "database" => Some(PackageShape::Database),
                    "card" => Some(PackageShape::Card),
                    "agent" | "storage" | "component1" | "component2" | "artifact" => {
                        Some(PackageShape::Unpainted)
                    }
                    _ => Some(PackageShape::Folder),
                },
            ),
            "colorarrowseparationspace" => apply(
                &mut result.activity_track_gap,
                &mut priorities[25],
                priority,
                rule,
                |value| value.parse::<u16>().ok(),
            ),
            "horizontalalignment" => apply(
                &mut result.horizontal_alignment,
                &mut priorities[23],
                priority,
                rule,
                alignment,
            ),
            "defaulttextalignment"
                if diagram == "sequencediagram"
                    && matches!(
                        kind,
                        "participant"
                            | "actor"
                            | "boundary"
                            | "control"
                            | "entity"
                            | "database"
                            | "collections"
                            | "queue"
                    ) =>
            {
                apply(
                    &mut result.horizontal_alignment,
                    &mut priorities[23],
                    priority,
                    rule,
                    alignment,
                )
            }
            "defaulttextalignment" => apply(
                &mut result.default_alignment,
                &mut priorities[24],
                priority,
                rule,
                alignment,
            ),
            "showstereotype" => apply(
                &mut result.show_stereotype,
                &mut priorities[22],
                priority,
                rule,
                |value| match value.to_ascii_lowercase().as_str() {
                    "false" => Some(false),
                    "true" => Some(true),
                    _ => None,
                },
            ),
            "padding" => apply(
                &mut result.padding,
                &mut priorities[18],
                priority,
                rule,
                insets,
            ),
            "margin" => apply(
                &mut result.margin,
                &mut priorities[19],
                priority,
                rule,
                insets,
            ),
            "diagonalcorner" => apply(
                &mut result.diagonal_corner,
                &mut priorities[20],
                priority,
                rule,
                nonnegative,
            ),
            "shadowing" => apply(
                &mut result.shadow,
                &mut priorities[21],
                priority,
                rule,
                |value| {
                    let legacy = rule.selectors.first().is_some_and(|s| s == "skinparam");
                    if legacy {
                        let global_or_note = rule.selectors[1].is_empty()
                            && matches!(
                                rule.name.to_ascii_lowercase().as_str(),
                                "shadowing" | "noteshadowing"
                            );
                        match value.to_ascii_lowercase().as_str() {
                            "false" => return Some(0.0),
                            "true" => return Some(3.0),
                            "no" if global_or_note => return Some(0.0),
                            "yes" if global_or_note => return Some(3.0),
                            _ => {}
                        }
                    }
                    let digits: String = value
                        .chars()
                        .filter(|ch| ch.is_ascii_digit() || *ch == '.')
                        .collect();
                    Some(nonnegative(&digits).unwrap_or(1.5))
                },
            ),
            "roundcorner" => apply(
                &mut result.corner_radius,
                &mut priorities[6],
                priority,
                rule,
                |value| {
                    value
                        .parse::<u16>()
                        .ok()
                        .map(|pixels| f64::from(pixels) / 2.0)
                },
            ),
            "stereotypefontcolor" => apply(
                &mut stereotype_text,
                &mut priorities[4],
                priority,
                rule,
                ink_color,
            ),
            "stereotypefontsize" => apply(
                &mut result.stereotype_size,
                &mut priorities[5],
                priority,
                rule,
                font_size,
            ),
            _ => {}
        }
    }
    if let Some(Styled { value, origin }) = fill {
        set_fill(&mut result, value, &origin);
    }
    if let Some(Styled { value, origin }) = stroke {
        if let Some((color, opacity)) = value {
            result.stroke = Some(Styled {
                value: color,
                origin: origin.clone(),
            });
            result.stroke_opacity = opacity.map(|value| Styled { value, origin });
        } else {
            result.transparent_stroke = Some(Styled {
                value: true,
                origin,
            });
        }
    }
    if let Some(Styled { value, origin }) = head {
        if let Some((color, opacity)) = value {
            result.head_color = Some(Styled {
                value: color,
                origin: origin.clone(),
            });
            result.head_opacity = opacity.map(|value| Styled { value, origin });
        } else {
            result.transparent_head = Some(Styled {
                value: true,
                origin,
            });
        }
    }
    (result.text, result.text_opacity) = split_ink(text);
    (result.hyperlink_color, result.hyperlink_opacity) = split_ink(hyperlink);
    (result.stereotype_text, result.stereotype_text_opacity) = split_ink(stereotype_text);
    result
}

fn split_ink(
    ink: Option<Styled<([u8; 3], Option<u8>)>>,
) -> (Option<Styled<[u8; 3]>>, Option<Styled<u8>>) {
    let Some(Styled {
        value: (color, opacity),
        origin,
    }) = ink
    else {
        return (None, None);
    };
    (
        Some(Styled {
            value: color,
            origin: origin.clone(),
        }),
        opacity.map(|value| Styled { value, origin }),
    )
}

fn nonnegative(value: &str) -> Option<f64> {
    value
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

fn insets(value: &str) -> Option<Insets> {
    let values = value
        .split_whitespace()
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let (top, right, bottom, left) = match values.as_slice() {
        &[a] => (a, a, a, a),
        &[a, b] => (a, b, a, b),
        &[a, b, c] => (a, b, c, b),
        &[a, b, c, d] => (a, b, c, d),
        _ => return None,
    };
    Some(Insets {
        top: top.into(),
        right: right.into(),
        bottom: bottom.into(),
        left: left.into(),
    })
}

pub(crate) fn component_elk_label_width(rules: &[StyleProperty]) -> f64 {
    let skin_value = |name| {
        rules.iter().rev().find(|rule| {
            rule.selectors == ["skinparam", ""] && rule.name.eq_ignore_ascii_case(name)
        })
    };
    skin_value("wrapmessagewidth")
        .or_else(|| skin_value("maxmessagesize"))
        .and_then(|rule| wrap_width(&rule.value))
        .unwrap_or(f64::INFINITY)
}

fn wrap_width(value: &str) -> Option<f64> {
    let digits = value.strip_prefix('-').unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Some(f64::INFINITY);
    }
    let width = digits.parse::<f64>().ok()?;
    Some(if width == 0.0 { f64::INFINITY } else { width })
}

fn dash(text: &str) -> Option<Option<DashPattern>> {
    if text.is_empty() {
        return Some(None);
    }
    let mut parts = text
        .split(['-', ';', ','])
        .filter(|part| !part.trim().is_empty());
    let Some(ink) = parts
        .next()
        .and_then(|part| part.trim().parse::<f64>().ok())
    else {
        return Some(None);
    };
    let gap = match parts.next() {
        Some(part) => part.trim().parse::<f64>().unwrap_or(0.0),
        None => ink,
    };
    Some(
        (ink.is_finite() && gap.is_finite() && ink > 0.0 && gap > 0.0)
            .then_some(DashPattern { ink, gap }),
    )
}

fn set_fill(style: &mut ElementStyle, fill: Background, origin: &Origin) {
    style.fill = None;
    style.fill_end = None;
    style.transparent_fill = None;
    style.fill_opacity = None;
    match fill {
        Background::Transparent => {
            style.transparent_fill = Some(Styled {
                value: true,
                origin: origin.clone(),
            })
        }
        Background::Colored {
            top,
            bottom,
            opacity,
        } => {
            style.fill = Some(Styled {
                value: top,
                origin: origin.clone(),
            });
            style.fill_end = bottom;
            style.fill_opacity = opacity.map(|value| Styled {
                value,
                origin: origin.clone(),
            });
        }
    }
}

pub(crate) fn inline_background(
    style: &mut ElementStyle,
    color: &str,
    origin: &Origin,
) -> Result<(), Diagnostic> {
    let fill = background(color).ok_or_else(|| {
        Diagnostic::located(
            DiagnosticKind::Unsupported,
            format!("Unsupported inline color '{color}'"),
            origin.location().clone(),
        )
    })?;
    set_fill(style, fill, origin);
    Ok(())
}

pub(crate) fn inline_colors(
    effective: &mut ElementStyle,
    token: &str,
    origin: &Origin,
) -> Result<(), Diagnostic> {
    let invalid = || {
        Diagnostic::located(
            DiagnosticKind::Unsupported,
            format!("Unsupported inline colors '{token}'"),
            origin.location().clone(),
        )
    };
    let mut style = effective.clone();
    let token = token.strip_prefix('#').unwrap_or(token);
    for part in token.split(';') {
        let (role, value) = part.split_once(':').unwrap_or(("back", part));
        match role.to_ascii_lowercase().as_str() {
            "back" => set_fill(&mut style, background(value).ok_or_else(invalid)?, origin),
            "text" => {
                (style.text, style.text_opacity) = split_ink(Some(Styled {
                    value: ink_color(value).ok_or_else(invalid)?,
                    origin: origin.clone(),
                }));
            }
            "line" | "line.dashed" | "line.dotted" | "line.bold" => {
                if value
                    .trim_start_matches('#')
                    .eq_ignore_ascii_case("transparent")
                {
                    style.stroke = None;
                    style.stroke_opacity = None;
                    style.transparent_stroke = Some(Styled {
                        value: true,
                        origin: origin.clone(),
                    });
                } else {
                    let (value, opacity) = paint_color(value).ok_or_else(invalid)?;
                    style.stroke = Some(Styled {
                        value,
                        origin: origin.clone(),
                    });
                    style.stroke_opacity = opacity.map(|value| Styled {
                        value,
                        origin: origin.clone(),
                    });
                    style.transparent_stroke = None;
                }
                if let Some((_, pattern)) = role.split_once('.') {
                    connector::ConnectorStyle::parse(pattern, false)
                        .ok_or_else(invalid)?
                        .apply(&mut style, origin);
                }
            }
            _ => return Err(invalid()),
        }
    }
    *effective = style;
    Ok(())
}

pub(crate) fn declaration_adornments(mut tail: &str) -> Option<(Vec<&str>, Option<String>, &str)> {
    let mut roles = Vec::new();
    while let Some(rest) = tail.strip_prefix("<<") {
        let (role, remainder) = rest.split_once(">>")?;
        if role.trim().is_empty() {
            return None;
        }
        roles.push(role);
        tail = remainder.trim_start();
    }
    let (color, tail) = if tail.starts_with('#') {
        let end = tail.find(char::is_whitespace).unwrap_or(tail.len());
        (Some(tail[..end].to_owned()), tail[end..].trim_start())
    } else {
        (None, tail)
    };
    Some((roles, color, tail))
}

enum Background {
    Transparent,
    Colored {
        top: [u8; 3],
        bottom: Option<GradientStop>,
        opacity: Option<u8>,
    },
}

pub(crate) fn stroke_color(value: &str) -> Option<diagrs_core::StrokeColor> {
    let (rgb, opacity) = ink_color(value)?;
    Some(diagrs_core::StrokeColor { rgb, opacity })
}

pub(crate) fn ink_color(value: &str) -> Option<([u8; 3], Option<u8>)> {
    if value
        .trim()
        .trim_start_matches('#')
        .eq_ignore_ascii_case("transparent")
    {
        Some(([0, 0, 0], Some(0)))
    } else {
        paint_color(value)
    }
}

fn paint_color(value: &str) -> Option<([u8; 3], Option<u8>)> {
    let value = value.trim();
    let rgba = value.strip_prefix('#').unwrap_or(value);
    if rgba.len() == 8 && rgba.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Some((
            rgb(&rgba[..6])?,
            Some(u8::from_str_radix(&rgba[6..], 16).ok()?),
        ));
    }
    rgb(value).map(|color| (color, None))
}

fn background(value: &str) -> Option<Background> {
    if value
        .trim_start_matches('#')
        .eq_ignore_ascii_case("transparent")
    {
        return Some(Background::Transparent);
    }
    for (separator, direction) in [
        ('-', GradientDirection::Down),
        ('|', GradientDirection::Right),
        ('/', GradientDirection::DownRight),
        ('\\', GradientDirection::UpRight),
    ] {
        if let Some((top, bottom)) = value.split_once(separator) {
            let (top, opacity) = paint_color(top)?;
            let (color, end_opacity) = paint_color(bottom)?;
            return Some(Background::Colored {
                top,
                bottom: Some(GradientStop {
                    color,
                    direction,
                    opacity: end_opacity,
                }),
                opacity,
            });
        }
    }
    paint_color(value).map(|(top, opacity)| Background::Colored {
        top,
        bottom: None,
        opacity,
    })
}

fn alignment(value: &str) -> Option<diagrs_core::rich_text::TextAlign> {
    use diagrs_core::rich_text::TextAlign;
    match value.to_ascii_lowercase().as_str() {
        "left" => Some(TextAlign::Left),
        "center" => Some(TextAlign::Center),
        "right" | "right:right" => Some(TextAlign::Right),
        _ => None,
    }
}

pub(crate) fn sequence_message_alignment(
    rules: &[StyleProperty],
) -> Option<Styled<diagrs_sequence::MessageLabelAlignment>> {
    use diagrs_sequence::MessageLabelAlignment;
    let mut result = None;
    let mut priority = None;
    for rule in rules {
        let level = match &rule.selectors[..] {
            [marker, scope] if marker == "skinparam" => {
                let key = format!("{scope}{}", rule.name).to_ascii_lowercase();
                if !matches!(
                    key.as_str(),
                    "sequencemessagealignment" | "defaulttextalignment"
                ) {
                    continue;
                }
                0
            }
            _ => {
                let Some((level, name)) = matches(rule, "sequencediagram", "arrow", &[]) else {
                    continue;
                };
                if name != "horizontalalignment" {
                    continue;
                }
                level
            }
        };
        apply(&mut result, &mut priority, level, rule, |value| match value
            .to_ascii_lowercase()
            .as_str()
        {
            "first" => Some(MessageLabelAlignment::First),
            "direction" => Some(MessageLabelAlignment::Direction),
            "reversedirection" => Some(MessageLabelAlignment::ReverseDirection),
            "center" => Some(MessageLabelAlignment::Absolute(
                diagrs_core::rich_text::TextAlign::Center,
            )),
            "right" => Some(MessageLabelAlignment::Absolute(
                diagrs_core::rich_text::TextAlign::Right,
            )),
            _ => Some(MessageLabelAlignment::Absolute(
                diagrs_core::rich_text::TextAlign::Left,
            )),
        });
    }
    result
}

pub(crate) fn component_label_alignment(
    rules: &[StyleProperty],
    kind: &str,
    roles: &[String],
) -> Option<diagrs_structural::LabelAlignment> {
    let mut result = None;
    let mut priority = None;
    for rule in rules {
        let level = if rule.selectors == ["skinparam", ""]
            && rule.name.eq_ignore_ascii_case("defaultTextAlignment")
        {
            0
        } else {
            let Some((level, name)) = matches(rule, "componentdiagram", kind, roles) else {
                continue;
            };
            if name != "horizontalalignment" {
                continue;
            }
            level + 1
        };
        apply(&mut result, &mut priority, level, rule, alignment);
    }
    result.map(|style| style.value)
}

/// Graphviz's explicit structural link types use a separate legacy stroke
/// from the style signature that applies to an ordinary arrow.
pub(crate) fn legacy_arrow_stroke(rules: &[StyleProperty]) -> ElementStyle {
    let legacy = |scoped: &'static str, flat: &'static str| {
        rules.iter().rev().filter(move |rule| {
            let [marker, scope] = rule.selectors.as_slice() else {
                return false;
            };
            marker == "skinparam"
                && ((scope.is_empty() && rule.name.eq_ignore_ascii_case(flat))
                    || (scope.eq_ignore_ascii_case("arrow")
                        && rule.name.eq_ignore_ascii_case(scoped)))
        })
    };
    let mut result = ElementStyle::default();
    for rule in legacy("thickness", "arrowthickness") {
        if let Ok(value) = rule.value.parse::<f64>() {
            if value.is_finite() && value >= 0.0 {
                result.stroke_width = Some(Styled {
                    value,
                    origin: rule.origin.clone(),
                });
                return result;
            }
        }
    }
    if let Some(rule) = legacy("style", "arrowstyle").next() {
        let (pattern, width) = match rule.value.to_ascii_lowercase().as_str() {
            "dashed" => (Some(DashPattern::DASHED), 1.0),
            "dotted" => (Some(DashPattern::DOTTED), 1.0),
            "bold" => (None, 2.0),
            _ => return result,
        };
        result.stroke_width = Some(Styled {
            value: width,
            origin: rule.origin.clone(),
        });
        if let Some(pattern) = pattern {
            result.dash = Some(Styled {
                value: Some(pattern),
                origin: rule.origin.clone(),
            });
        }
    }
    result
}

/// An arrow's own background can back its label. Diagram, canvas, and
/// other inherited backgrounds do not request an opaque label.
pub(crate) fn edge_background(rules: &[StyleProperty], diagram: &str) -> Option<Styled<[u8; 3]>> {
    let mut result = None;
    let mut priority = None;
    for rule in rules {
        let explicit = match &rule.selectors[..] {
            [marker, scope] if marker == "skinparam" => {
                scope.eq_ignore_ascii_case("arrow")
                    || (scope.is_empty() && rule.name.eq_ignore_ascii_case("ArrowBackgroundColor"))
            }
            selectors => selectors
                .iter()
                .flat_map(|selector| selector.split_whitespace())
                .any(|token| token.eq_ignore_ascii_case("arrow")),
        };
        if !explicit {
            continue;
        }
        let Some((level, name)) = matches(rule, diagram, "arrow", &[]) else {
            continue;
        };
        if name == "backgroundcolor" {
            apply(&mut result, &mut priority, level, rule, |value| {
                if value.eq_ignore_ascii_case("transparent") {
                    Some(None)
                } else {
                    rgb(value).map(Some)
                }
            });
        }
    }
    result.and_then(|style| {
        Some(Styled {
            value: style.value?,
            origin: style.origin,
        })
    })
}

fn matches(
    rule: &StyleProperty,
    diagram: &str,
    kind: &str,
    roles: &[String],
) -> Option<(usize, String)> {
    let name = rule.name.to_ascii_lowercase();
    if let [marker, scope] = &rule.selectors[..] {
        if marker == "skinparam" {
            return skin(scope, &name, diagram, kind, roles);
        }
    }
    if matches!(
        name.as_str(),
        "defaulttextalignment" | "colorarrowseparationspace"
    ) {
        return None;
    }
    let document = if matches!(diagram, "jsondiagram" | "filesdiagram") {
        ""
    } else {
        "document"
    };
    let signature = ["root", "element", document, diagram];
    // Java compares ordinary declarations in source order. Stereotype
    // declarations get a separate priority band.
    let mut priority = 0;
    for level in &rule.selectors {
        let alternative = level
            .split(',')
            .filter_map(|path| {
                let mut weight = 0;
                for selector in path.split_whitespace() {
                    if let Some(role) = selector.strip_prefix('.') {
                        if !roles.iter().any(|name| name.eq_ignore_ascii_case(role)) {
                            return None;
                        }
                        weight = 32;
                    } else if !signature
                        .iter()
                        .copied()
                        .chain(kind.split_ascii_whitespace())
                        .any(|name| !name.is_empty() && selector.eq_ignore_ascii_case(name))
                        && !(kind == "package" && selector.eq_ignore_ascii_case("group"))
                    {
                        return None;
                    }
                }
                Some(weight)
            })
            .max()?;
        priority = priority.max(alternative);
    }
    Some((priority, name))
}

fn skin(
    scope: &str,
    name: &str,
    diagram: &str,
    kind: &str,
    roles: &[String],
) -> Option<(usize, String)> {
    let package_group = kind.starts_with("group ");
    let kind = kind.strip_prefix("group ").unwrap_or(kind);
    // Legacy title aliases address the diagram annotation. The symbol title
    // inherits the ordinary symbol aliases.
    let kind = kind
        .strip_suffix(" composite title")
        .or_else(|| kind.strip_suffix(" title"))
        .unwrap_or(kind);
    let (name, role) = name
        .split_once("<<")
        .map_or((name, None), |(name, role)| (name, role.strip_suffix(">>")));
    if role.is_some_and(|role| !roles.iter().any(|name| name.eq_ignore_ascii_case(role))) {
        return None;
    }
    let scope = scope.to_ascii_lowercase();
    let (scope, scoped_role) = scope
        .split_once("<<")
        .map_or((scope.as_str(), None), |(scope, role)| {
            (scope, role.strip_suffix(">>"))
        });
    if scoped_role.is_some_and(|role| !roles.iter().any(|name| name.eq_ignore_ascii_case(role))) {
        return None;
    }
    if diagram == "timingdiagram"
        && matches!(kind, "" | "robust" | "concise" | "timeline" | "timegrid")
    {
        let key = format!("{scope}{name}");
        let property = match key.as_str() {
            "defaultfontcolor" => "fontcolor",
            "defaultfontsize" => "fontsize",
            "defaultfontname" => "fontname",
            "hyperlinkcolor" => "hyperlinkcolor",
            "hyperlinkunderline" => "hyperlinkunderlinethickness",
            _ => return None,
        };
        return Some((0, property.to_owned()));
    }
    if kind == "note"
        && matches!(
            (scope, name),
            (
                "",
                "noteborderstyle" | "notelinestyle" | "notelinethickness"
            ) | ("note", "borderstyle" | "linestyle" | "linethickness")
        )
    {
        return None;
    }
    if kind == "port" && (scope == "port" || (scope.is_empty() && name.starts_with("port"))) {
        return None;
    }
    if matches!(
        name,
        "hyperlinkunderlinethickness" | "hyperlinkunderlinestyle"
    ) {
        return None;
    }
    if diagram == "activitydiagram"
        && kind == "circle start"
        && matches!(
            (scope, name),
            ("", "activitystartcolor") | ("activity", "startcolor")
        )
    {
        return Some((0, "backgroundcolor".to_owned()));
    }
    if diagram == "activitydiagram"
        && matches!(
            (kind, scope, name),
            ("circle stop", "", "activitystopcolor")
                | ("circle stop", "activity", "stopcolor")
                | ("circle end", "", "activityendcolor")
                | ("circle end", "activity", "endcolor")
        )
    {
        return Some((0, "linecolor".to_owned()));
    }
    if diagram == "sequencediagram" {
        if matches!(
            (scope, name),
            ("", "sequencegroupbackgroundcolor") | ("sequencegroup", "backgroundcolor")
        ) {
            return (kind == "groupheader").then(|| (0, "backgroundcolor".to_owned()));
        }
        if matches!(
            (scope, name),
            ("", "sequencegroupbordercolor") | ("sequencegroup", "bordercolor")
        ) {
            return matches!(kind, "group" | "groupheader").then(|| (0, "linecolor".to_owned()));
        }
        if kind == "activationbox"
            && matches!(
                (scope, name),
                ("", "sequencelifelinebackgroundcolor") | ("sequencelifeline", "backgroundcolor")
            )
        {
            return Some((0, "backgroundcolor".to_owned()));
        }
        if kind == "lifeline delay" && scope.is_empty() && name == "sequencelifelinebordercolor" {
            return Some((0, "linecolor".to_owned()));
        }
    }
    let (specificity, property) = if package_group
        && matches!(
            (scope, name),
            ("", "packagebackgroundcolor" | "packagebordercolor")
                | ("package", "backgroundcolor" | "bordercolor")
        ) {
        let property = name.strip_prefix("package").unwrap_or(name);
        (0, property)
    } else if scope.is_empty() {
        if name == "colorarrowseparationspace" && diagram == "activitydiagram" && kind == "arrow" {
            return Some((0, name.to_owned()));
        }
        if name == "minclasswidth" {
            return Some((0, "minimumwidth".to_owned()));
        }
        if name == "defaulttextalignment" {
            return (!matches!(kind, "class" | "class header")).then(|| (0, name.to_owned()));
        }
        if name == "notetextalignment" && kind == "note" {
            return Some((0, "horizontalalignment".to_owned()));
        }
        if name == "hyperlinkunderline" {
            return Some((0, "hyperlinkunderlinethickness".to_owned()));
        }
        if name == "hyperlinkcolor" {
            return Some((0, name.to_owned()));
        }
        if name == "packagestyle" && kind == "package" {
            return Some((16, name.to_owned()));
        }
        if (name == "wrapwidth" && kind != "canvas")
            || (name == "maxmessagesize" && diagram == "sequencediagram" && kind == "arrow")
        {
            return Some((0, name.to_owned()));
        }
        const PROPERTIES: &[&str] = &[
            "stereotypefontcolor",
            "stereotypefontsize",
            "horizontalalignment",
            "backgroundcolor",
            "bordercolor",
            "headcolor",
            "linecolor",
            "borderthickness",
            "linethickness",
            "linestyle",
            "borderstyle",
            "style",
            "minimumwidth",
            "maximumwidth",
            "fontstyle",
            "fontname",
            "thickness",
            "fontcolor",
            "fontsize",
            "roundcorner",
            "diagonalcorner",
            "shadowing",
            "color",
        ];
        let property = PROPERTIES
            .iter()
            .find(|property| name.ends_with(**property))?;
        let prefix = &name[..name.len() - property.len()];
        let prefix = match (prefix, kind, *property) {
            (
                "sequencedelay",
                "lifeline delay",
                "fontcolor" | "fontname" | "fontsize" | "fontstyle" | "bordercolor",
            ) => "lifeline delay",
            ("class", "class", "fontcolor" | "fontname" | "fontsize" | "fontstyle") => return None,
            ("classattribute", "class", "fontcolor" | "fontname" | "fontsize" | "fontstyle") => {
                "class"
            }
            (
                "classattribute" | "class",
                "class header",
                "fontcolor" | "fontname" | "fontsize" | "fontstyle",
            )
            | ("classheader", "class header", "backgroundcolor") => "class header",
            ("objectattribute", "object", "fontcolor" | "fontname" | "fontsize" | "fontstyle") => {
                "object"
            }
            _ => prefix,
        };
        if kind == "canvas" {
            if name != "backgroundcolor" {
                return None;
            }
            (0, *property)
        } else if !kind.is_empty() && applies_to(prefix, diagram, kind) {
            (0, *property)
        } else if (prefix.is_empty()
            && matches!(*property, "roundcorner" | "diagonalcorner" | "shadowing"))
            || (matches!(prefix, "" | "default")
                && matches!(
                    *property,
                    "fontcolor" | "fontsize" | "fontstyle" | "fontname"
                )
                && !matches!(
                    kind,
                    "title" | "header" | "caption" | "footer" | "legend" | "box"
                ))
        {
            (0, *property)
        } else {
            return None;
        }
    } else if scope == "class"
        && kind == "class"
        && matches!(name, "fontcolor" | "fontname" | "fontsize" | "fontstyle")
    {
        return None;
    } else if (matches!(name, "fontcolor" | "fontname" | "fontsize" | "fontstyle")
        && matches!(
            (scope, kind),
            ("class" | "classattribute", "class header")
                | ("classattribute", "class")
                | ("objectattribute", "object")
        ))
        || (scope == "classheader" && kind == "class header" && name == "backgroundcolor")
        || applies_to(scope, diagram, kind)
    {
        (0, name)
    } else {
        return None;
    };
    Some((
        if role.is_some() || scoped_role.is_some() {
            32
        } else {
            specificity
        },
        match property {
            "style" if kind == "arrow" => "linestyle",
            "borderstyle" => "linestyle",
            _ => property,
        }
        .to_owned(),
    ))
}

fn applies_to(scope: &str, diagram: &str, kind: &str) -> bool {
    scope == kind || (diagram == "sequencediagram" && scope.strip_prefix("sequence") == Some(kind))
}

fn apply<T>(
    slot: &mut Option<Styled<T>>,
    previous: &mut Option<usize>,
    priority: usize,
    rule: &StyleProperty,
    parse: impl Fn(&str) -> Option<T>,
) {
    if previous.is_none_or(|value| value <= priority) {
        if let Some(value) = parse(&rule.value) {
            *slot = Some(Styled {
                value,
                origin: rule.origin.clone(),
            });
            *previous = Some(priority);
        }
    }
}

pub(crate) fn rgb(text: &str) -> Option<[u8; 3]> {
    let unprefixed = text.strip_prefix('#').unwrap_or(text);
    let name = unprefixed.to_ascii_lowercase();
    let archimate = match name.as_str() {
        "application" => [0xc2, 0xf0, 0xff],
        "business" => [0xff, 0xff, 0xcc],
        "implementation" => [0xff, 0xe0, 0xe0],
        "motivation" => [0xcc, 0xcc, 0xff],
        "physical" => [0x97, 0xff, 0x97],
        "strategy" => [0xf8, 0xe7, 0xc0],
        "technology" => [0xc9, 0xff, 0xc9],
        _ => {
            let color = if matches!(name.len(), 3 | 6)
                && name.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                format!("#{name}").parse::<svgtypes::Color>().ok()?
            } else {
                name.parse::<svgtypes::Color>().ok()?
            };
            return (color.alpha == 255).then_some([color.red, color.green, color.blue]);
        }
    };
    Some(archimate)
}

fn font_size(text: &str) -> Option<f64> {
    text.parse::<u16>()
        .ok()
        .filter(|size| *size > 0)
        .map(f64::from)
}

pub(crate) fn inline_fill(color: &str, origin: &Origin) -> Result<Styled<[u8; 3]>, Diagnostic> {
    rgb(color)
        .map(|value| Styled {
            value,
            origin: origin.clone(),
        })
        .ok_or_else(|| {
            Diagnostic::located(
                DiagnosticKind::Unsupported,
                format!("Unsupported inline fill color '{color}'"),
                origin.location().clone(),
            )
        })
}
