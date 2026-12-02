use diagrs_core::{
    Annotation, AnnotationKind, Diagnostic, DiagnosticKind, DocumentPresentation, Hyperlink,
    InlineLink, Sprite, StyleProperty, TextReference, TextReferenceKind,
};

use crate::ast::{shared::Command, Ast, NodeKind};

/// Collect text and resources after family lowering so references can resolve forward.
pub(crate) fn collect<Id>(
    ast: &Ast,
    presentation: &mut DocumentPresentation<Id>,
    resolve: impl Fn(&str) -> Option<Id>,
    diagnostics: &mut Vec<Diagnostic>,
    styles: &[StyleProperty],
    diagram: &str,
) {
    enum Payload {
        Annotation(usize),
        Sprite(usize),
    }
    let mut payload = None;
    let mut sources = Vec::new();
    for node in ast.nodes() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        if let NodeKind::Shared(command) = &node.kind {
            match command {
                Command::Annotation {
                    kind,
                    placement,
                    targets,
                    color,
                    text,
                } => {
                    let targets = targets
                        .iter()
                        .filter_map(|name| {
                            resolve(name).or_else(|| {
                                diagnostics.push(Diagnostic::located(
                                    DiagnosticKind::Resolution,
                                    format!("Unknown note target '{name}'"),
                                    origin.location().clone(),
                                ));
                                None
                            })
                        })
                        .collect();
                    let mut source = crate::creole::LabelSource::new(ast.expanded);
                    if !text.is_empty() {
                        source.append(text, &node.span, true);
                    }
                    sources.push(source);
                    payload = Some(Payload::Annotation(presentation.annotations.len()));
                    let mut style = crate::styles::resolve(
                        styles,
                        diagram,
                        match kind {
                            AnnotationKind::Title => "title",
                            AnnotationKind::Caption => "caption",
                            AnnotationKind::Header => "header",
                            AnnotationKind::Footer => "footer",
                            AnnotationKind::Legend => "legend",
                            AnnotationKind::Note => "note",
                        },
                        &[],
                    );
                    if let Some(color) = color {
                        match crate::styles::inline_fill(color, origin) {
                            Ok(fill) => {
                                style.fill = Some(fill);
                                style.fill_end = None;
                            }
                            Err(diagnostic) => diagnostics.push(diagnostic),
                        }
                    }
                    presentation.annotations.push(Annotation {
                        kind: *kind,
                        placement: placement.clone(),
                        text: text.clone(),
                        display: String::new(),
                        style,
                        links: Vec::new(),
                        rich: None,
                        targets,
                        origin: origin.clone(),
                    });
                }
                Command::Sprite {
                    name,
                    format,
                    inline_data,
                    multiline,
                } => {
                    payload = multiline.then_some(Payload::Sprite(presentation.sprites.len()));
                    presentation.sprites.push(Sprite {
                        name: name.clone(),
                        format: format.clone(),
                        data: inline_data.clone().unwrap_or_default(),
                        origin: origin.clone(),
                        image: None,
                    });
                }
                Command::EndText => payload = None,
                Command::TextLine(line) => {
                    let text = match payload {
                        Some(Payload::Annotation(index)) => {
                            sources[index].append_payload_line(line, &node.span);
                            &mut presentation.annotations[index].text
                        }
                        Some(Payload::Sprite(index)) => &mut presentation.sprites[index].data,
                        None => continue,
                    };
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(line);
                }
                _ => {}
            }
        }
        let association = match &node.kind {
            NodeKind::Declaration(item) => item.alias.as_deref().or(Some(&item.name)),
            NodeKind::Sequence(crate::ast::sequence::Command::Participant(item)) => {
                item.alias.as_deref().or(Some(&item.name))
            }
            NodeKind::Shared(Command::Link { target }) => {
                if resolve(target).is_none() {
                    diagnostics.push(Diagnostic::located(
                        DiagnosticKind::Resolution,
                        format!("Unknown hyperlink owner '{target}'"),
                        origin.location().clone(),
                    ));
                }
                Some(target.as_str())
            }
            _ => None,
        };
        let line = ast.expanded.text().slice(&node.span).unwrap();
        let mut tokens = references(line).peekable();
        if tokens.peek().is_none() {
            continue;
        }
        let authored_file = ast
            .expanded
            .files()
            .iter()
            .find(|file| file.slice(&origin.authored) == Some(line));
        for (start, end, kind) in tokens {
            let base = node.span.bytes().start;
            if let TextReferenceKind::Link { target, label } = &kind {
                if let Some(id) = association
                    .and_then(&resolve)
                    .filter(|_| outside_quoted_name(&line[..start]))
                {
                    if let Some(link) = https_link(target, label.clone()) {
                        presentation.object_links.push((id, link));
                    }
                }
            }
            presentation.references.push(TextReference {
                kind,
                authored: line[start..end].to_owned(),
                expanded: ast.expanded.text().span(base + start..base + end).unwrap(),
                source: authored_file.and_then(|file| {
                    let offset = origin.authored.bytes().start;
                    file.span(offset + start..offset + end)
                }),
                origin: origin.clone(),
                owner: association.map(str::to_owned),
            });
        }
    }
    for (annotation, source) in presentation.annotations.iter_mut().zip(sources) {
        annotation.display = display_with_references(
            &annotation.text,
            |_, _| {},
            |range, link| {
                annotation.links.push(InlineLink { range, link });
            },
        );
        let rich = source.parse(true);
        if crate::creole::styled(&rich, &annotation.text) {
            annotation.rich = Some(rich);
        }
    }
}

fn https_link(target: &str, label: Option<String>) -> Option<Hyperlink> {
    if !target.starts_with("https://")
        || target
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\')
    {
        return None;
    }
    let url = url::Url::parse(target).ok()?;
    (url.host().is_some() && url.username().is_empty() && url.password().is_none()).then(|| {
        Hyperlink {
            destination: url.into(),
            label,
        }
    })
}

fn outside_quoted_name(prefix: &str) -> bool {
    let (mut quote, mut escaped) = (None, false);
    for ch in prefix.chars() {
        if escaped {
            escaped = false;
        } else if let Some(end) = quote {
            if ch == end {
                quote = None;
            } else if ch == '\\' {
                escaped = true;
            }
        } else {
            quote = match ch {
                '"' => Some('"'),
                '[' => Some(']'),
                _ => None,
            };
        }
    }
    quote.is_none()
}

fn references(line: &str) -> impl Iterator<Item = (usize, usize, TextReferenceKind)> + '_ {
    let mut cursor = 0;
    std::iter::from_fn(move || {
        while cursor < line.len() {
            let rest = &line[cursor..];
            let match_at = if rest.starts_with("[[") {
                crate::creole::link_body(rest).and_then(|link| {
                    let (target, label) = link
                        .trim()
                        .split_once(char::is_whitespace)
                        .map_or((link.trim(), None), |(target, label)| {
                            (target, Some(label.trim().to_owned()))
                        });
                    (!target.is_empty()).then(|| {
                        (
                            link.len() + 4,
                            TextReferenceKind::Link {
                                target: target.to_owned(),
                                label,
                            },
                        )
                    })
                })
            } else if let Some(inner) = rest.strip_prefix("<$") {
                inner.split_once('>').map(|(name, _)| {
                    (
                        name.len() + 3,
                        TextReferenceKind::Sprite {
                            name: name
                                .split_whitespace()
                                .next()
                                .unwrap_or_default()
                                .to_owned(),
                        },
                    )
                })
            } else {
                [
                    "**", "//", "__", "~~", "<b>", "</b>", "<i>", "</i>", "<u>", "</u>", r"\n",
                ]
                .into_iter()
                .find(|token| {
                    rest.starts_with(token) && (*token != "//" || !line[..cursor].ends_with(':'))
                })
                .map(|token| (token.len(), TextReferenceKind::Markup))
            };
            let start = cursor;
            if let Some((length, reference)) = match_at {
                cursor += length;
                return Some((start, cursor, reference));
            }
            cursor += rest.chars().next().unwrap().len_utf8();
        }
        None
    })
}

/// Plain-text display for the supported PlantUML text constructs.
pub(crate) fn display_text(label: &str) -> String {
    display_with_references(label, |_, _| {}, |_, _| {})
}

fn display_with_references(
    label: &str,
    mut sprite: impl FnMut(&str, std::ops::Range<usize>),
    mut emit: impl FnMut(std::ops::Range<usize>, Hyperlink),
) -> String {
    let mut input = label;
    let mut result = String::new();
    while !input.is_empty() {
        if let Some(link) = crate::creole::link_body(input) {
            let tail = &input[link.len() + 4..];
            let (target, label) = link
                .trim()
                .split_once(char::is_whitespace)
                .unwrap_or((link.trim(), link.trim()));
            let label = label.trim();
            let start = result.len();
            result.push_str(if label.is_empty() { target } else { label });
            if start < result.len() {
                if let Some(link) = https_link(target, None) {
                    emit(start..result.len(), link);
                }
            }
            input = tail;
        } else if let Some((name, tail)) = input
            .strip_prefix("<$")
            .and_then(|value| value.split_once('>'))
        {
            let start = result.len();
            result.push_str(name.split_whitespace().next().unwrap_or_default());
            if crate::sprites::valid_name(name) {
                sprite(name, start..result.len());
            }
            input = tail;
        } else if let Some(tail) = input
            .strip_prefix(r"\n")
            .or_else(|| input.strip_prefix("<br>"))
        {
            result.push('\n');
            input = tail;
        } else if let Some((body, tail)) = ["**", "//", "__", "~~"]
            .iter()
            .find_map(|token| input.strip_prefix(token)?.split_once(token))
        {
            result.push_str(body);
            input = tail;
        } else if let Some(tail) = ["<b>", "</b>", "<i>", "</i>", "<u>", "</u>"]
            .iter()
            .find_map(|token| input.strip_prefix(token))
        {
            input = tail;
        } else {
            let ch = input.chars().next().unwrap();
            result.push(ch);
            input = &input[ch.len_utf8()..];
        }
    }
    result
}

/// Store a presentation override only when display differs from semantic text.
pub(crate) fn label_override(label: &str) -> Option<String> {
    let display = display_text(label);
    (label != display).then_some(display)
}

/// Collect sprite references alongside the existing rectangle label formatting.
pub(crate) fn label_bands(
    label: &str,
    rectangle: bool,
) -> Option<Vec<diagrs_structural::LabelBand>> {
    use diagrs_structural::{InlineSprite, LabelBand};

    let mut formatted = false;
    let bands = label
        .split(r"\n")
        .filter_map(|line| {
            if let Some(name) = line
                .strip_prefix("<$")
                .and_then(|line| line.strip_suffix('>'))
            {
                if rectangle && crate::sprites::valid_name(name) {
                    formatted = true;
                    return Some(LabelBand::Sprite(name.to_owned()));
                }
            }
            let heading = rectangle.then(|| line.strip_prefix("== ")).flatten();
            let line = heading.unwrap_or(line);
            let italic = rectangle
                .then(|| line.strip_prefix("//")?.strip_suffix("//"))
                .flatten();
            let line = italic.unwrap_or(line);
            let sized = rectangle
                .then(|| {
                    let (size, text) = line
                        .strip_prefix("<size:")?
                        .strip_suffix("</size>")?
                        .split_once('>')?;
                    Some((size.parse::<u16>().ok()?, text))
                })
                .flatten();
            let (size, line) = sized.map_or((None, line), |(size, text)| (Some(size), text));
            formatted |= heading.is_some() || sized.is_some();
            if size == Some(0) {
                return None;
            }
            let mut sprites = Vec::new();
            let text = display_with_references(
                line,
                |name, range| {
                    sprites.push(InlineSprite {
                        name: name.to_owned(),
                        range,
                    });
                },
                |_, _| {},
            );
            formatted |= !sprites.is_empty();
            Some(LabelBand::Text {
                text,
                sprites,
                size: size.map(f64::from).or(heading.map(|_| 16.0)),
                bold: heading.is_some(),
                italic: italic.is_some(),
            })
        })
        .collect();
    formatted.then_some(bands)
}
