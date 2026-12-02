use diagrs_core::{Diagnostic, DiagnosticKind, ElementStyle, Origin, StyleProperty, Styled};

use crate::ast::{shared::Command, Ast, NodeKind};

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
    let mut result = ElementStyle::default();
    let mut fill = None;
    let mut priorities = [None; 8];
    for rule in rules {
        let Some((specificity, name)) = matches(rule, diagram, kind, roles) else {
            continue;
        };
        let priority = specificity;
        match name.as_str() {
            "backgroundcolor" => apply(&mut fill, &mut priorities[0], priority, rule, background),
            "linecolor" | "bordercolor" | "color" if kind == "arrow" || name != "color" => {
                apply(&mut result.stroke, &mut priorities[1], priority, rule, rgb)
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
            "fontcolor" => apply(&mut result.text, &mut priorities[2], priority, rule, rgb),
            "fontsize" => apply(
                &mut result.font_size,
                &mut priorities[3],
                priority,
                rule,
                font_size,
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
                &mut result.stereotype_text,
                &mut priorities[4],
                priority,
                rule,
                rgb,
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
    if let Some(Styled {
        value: Background::Colored { top, bottom },
        origin,
    }) = fill
    {
        result.fill = Some(Styled { value: top, origin });
        result.fill_end = bottom;
    }
    result
}

enum Background {
    Transparent,
    Colored {
        top: [u8; 3],
        bottom: Option<[u8; 3]>,
    },
}

fn background(value: &str) -> Option<Background> {
    if value.eq_ignore_ascii_case("transparent") {
        return Some(Background::Transparent);
    }
    if let Some((top, bottom)) = value.split_once('-') {
        return Some(Background::Colored {
            top: rgb(top.trim())?,
            bottom: Some(rgb(bottom.trim())?),
        });
    }
    rgb(value).map(|top| Background::Colored { top, bottom: None })
}

pub(crate) fn component_label_alignment(
    rules: &[StyleProperty],
    kind: &str,
    roles: &[String],
) -> Option<diagrs_structural::LabelAlignment> {
    use diagrs_structural::LabelAlignment;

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
        apply(&mut result, &mut priority, level, rule, |value| match value
            .to_ascii_lowercase()
            .as_str()
        {
            "left" => Some(LabelAlignment::Left),
            "center" => Some(LabelAlignment::Center),
            "right" => Some(LabelAlignment::Right),
            _ => None,
        });
    }
    result.map(|style| style.value)
}

/// An arrow's own background can back its label. Diagram, canvas, and
/// other inherited backgrounds do not request an opaque label.
pub(crate) fn component_edge_background(rules: &[StyleProperty]) -> Option<Styled<[u8; 3]>> {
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
        let Some((level, name)) = matches(rule, "componentdiagram", "arrow", &[]) else {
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
    let signature = ["root", "element", "document", diagram, kind];
    let mut level = 0;
    let mut priority = 0;
    for selector in rule
        .selectors
        .iter()
        .flat_map(|path| path.split_whitespace())
    {
        if let Some(role) = selector.strip_prefix('.') {
            if !roles.iter().any(|name| name.eq_ignore_ascii_case(role)) {
                return None;
            }
            priority += 32;
        } else {
            let index = signature[level..]
                .iter()
                .position(|name| !name.is_empty() && selector.eq_ignore_ascii_case(name))?
                + level;
            level = index + 1;
            priority += match index {
                4 => 16,
                3 => 8,
                _ => 1,
            };
        }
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
    let (specificity, property) = if scope.is_empty() {
        const PROPERTIES: &[&str] = &[
            "stereotypefontcolor",
            "stereotypefontsize",
            "horizontalalignment",
            "backgroundcolor",
            "bordercolor",
            "linecolor",
            "borderthickness",
            "linethickness",
            "thickness",
            "fontcolor",
            "fontsize",
            "roundcorner",
            "color",
        ];
        let property = PROPERTIES
            .iter()
            .find(|property| name.ends_with(**property))?;
        let prefix = &name[..name.len() - property.len()];
        if kind == "canvas" {
            if name != "backgroundcolor" {
                return None;
            }
            (0, *property)
        } else if !kind.is_empty() && applies_to(prefix, diagram, kind) {
            (16, *property)
        } else if (prefix.is_empty() && *property == "roundcorner")
            || (matches!(prefix, "" | "default")
                && matches!(*property, "fontcolor" | "fontsize")
                && !matches!(
                    kind,
                    "title" | "header" | "caption" | "footer" | "legend" | "box"
                ))
        {
            (0, *property)
        } else {
            return None;
        }
    } else if applies_to(scope, diagram, kind) {
        (16, name)
    } else {
        return None;
    };
    Some((
        specificity
            + if role.is_some() || scoped_role.is_some() {
                32
            } else {
                0
            },
        property.to_owned(),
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
