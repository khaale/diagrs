use diagrs_structural::{
    Element, ElementKind, ElementStyle, Model, Presentation, StyleProperty, Styled,
};

/// Resolve the supported selector paths in declaration order. The authored
/// rules remain available to analysis clients, including uncomputed properties.
pub(crate) fn resolve(model: &Model, presentation: &mut Presentation) {
    for element in model.elements() {
        let mut style = ElementStyle::default();
        for rule in &presentation.styles {
            if matches_element(rule, element) {
                match rule.name.to_ascii_lowercase().as_str() {
                    "backgroundcolor" => apply(&mut style.fill, rule, rgb),
                    "linecolor" => apply(&mut style.stroke, rule, rgb),
                    "fontcolor" => apply(&mut style.text, rule, rgb),
                    "fontsize" => apply(&mut style.font_size, rule, font_size),
                    _ => {}
                }
            }
        }
        if style.fill.is_some()
            || style.stroke.is_some()
            || style.text.is_some()
            || style.font_size.is_some()
        {
            presentation.elements.insert(element.id, style);
        }
    }
}

fn matches_element(rule: &StyleProperty, element: &Element) -> bool {
    let kind = match element.kind {
        ElementKind::Component => "component",
        ElementKind::Package => "package",
        ElementKind::Interface => "interface",
        ElementKind::Rectangle | ElementKind::Port(_) => return false,
    };
    // These are the diagram-specific entity signatures for this subset.
    matches!(&rule.selectors[..], [diagram, entity]
        if diagram.eq_ignore_ascii_case("componentDiagram") && entity.eq_ignore_ascii_case(kind))
}

fn apply<T>(slot: &mut Option<Styled<T>>, rule: &StyleProperty, parse: impl Fn(&str) -> Option<T>) {
    if let Some(value) = parse(&rule.value) {
        *slot = Some(Styled {
            value,
            origin: rule.origin.clone(),
        });
    }
}

fn rgb(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let bytes = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some([bytes[1], bytes[2], bytes[3]])
}

fn font_size(text: &str) -> Option<f64> {
    text.parse::<u16>()
        .ok()
        .filter(|size| *size > 0)
        .map(f64::from)
}
