use diagrs_core::{
    rich_text::RichBlock, Annotation, AnnotationKind, Diagnostic, DiagnosticKind,
    DocumentPresentation, Hyperlink, InlineLink, NoteShape, Sprite, StyleProperty, TextReference,
    TextReferenceKind,
};

use crate::ast::{
    shared::{Command, NoteBinding},
    Ast, DiagramKind, NodeKind,
};

/// Collect text and resources after family lowering so references can resolve forward.
pub(crate) fn collect<Id>(
    ast: &Ast,
    presentation: &mut DocumentPresentation<Id>,
    resolve: impl Fn(&crate::ast::Node, &str) -> Option<Id>,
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
        let jaws_payload = ast.expanded.is_jaws_payload(&node.span);
        if let NodeKind::Shared(command) = &node.kind {
            match command {
                Command::Annotation {
                    kind,
                    binding,
                    note_shape,
                    placement,
                    targets,
                    color,
                    text,
                } => {
                    let family = ast.diagram_kind();
                    let valid = match binding {
                        NoteBinding::CompactSide => family == DiagramKind::Sequence,
                        NoteBinding::BareParticipant => {
                            family == DiagramKind::Sequence && targets.len() == 1
                        }
                        NoteBinding::BracedEntity => matches!(
                            family,
                            DiagramKind::Class
                                | DiagramKind::Object
                                | DiagramKind::Component
                                | DiagramKind::Deployment
                                | DiagramKind::UseCase
                                | DiagramKind::State
                        ),
                        NoteBinding::Member => family == DiagramKind::Class,
                        NoteBinding::Floating => family == DiagramKind::Activity,
                        NoteBinding::Alias(_) => matches!(
                            family,
                            DiagramKind::Class
                                | DiagramKind::Object
                                | DiagramKind::Component
                                | DiagramKind::Deployment
                                | DiagramKind::UseCase
                                | DiagramKind::State
                                | DiagramKind::Unknown
                        ),
                        NoteBinding::Relationship => {
                            family != DiagramKind::Sequence && family != DiagramKind::Timing
                        }
                        NoteBinding::Default if *kind == AnnotationKind::Note => match family {
                            DiagramKind::Sequence => match placement.as_str() {
                                "across" => targets.is_empty(),
                                "over" => (1..=2).contains(&targets.len()),
                                "left" | "right" => targets.len() <= 1,
                                _ => false,
                            },
                            _ => {
                                !matches!(placement.as_str(), "across" | "over")
                                    && targets.len() <= 1
                            }
                        },
                        NoteBinding::Default => true,
                    };
                    if !valid
                        || *note_shape != NoteShape::Default && family != DiagramKind::Sequence
                    {
                        diagnostics.push(Diagnostic::located(
                            DiagnosticKind::Unsupported,
                            "Unsupported note form for this diagram family",
                            origin.location().clone(),
                        ));
                    }
                    let mut suppressed = false;
                    let targets = targets
                        .iter()
                        .filter_map(|name| {
                            resolve(node, name).or_else(|| {
                                if *binding == NoteBinding::Member
                                    && name
                                        .split_once("::")
                                        .and_then(|(owner, _)| resolve(node, owner))
                                        .is_some()
                                {
                                    suppressed = true;
                                    return None;
                                }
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
                        source.append(text, &node.span, !matches!(binding, NoteBinding::Alias(_)));
                    }
                    let compact_opening =
                        (*binding == NoteBinding::CompactSide).then_some(&node.span);
                    sources.push((source, false, compact_opening));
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
                        if let Err(diagnostic) =
                            crate::styles::inline_background(&mut style, color, origin)
                        {
                            diagnostics.push(diagnostic);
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
                        without_leader: false,
                        note_shape: match (*kind, *note_shape) {
                            (AnnotationKind::Note, NoteShape::Default) => NoteShape::Folded,
                            (_, shape) => shape,
                        },
                        note_alias: match binding {
                            NoteBinding::Alias(alias) => Some(alias.clone()),
                            _ => None,
                        },
                        suppressed,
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
                Command::EndText => {
                    if let Some(Payload::Annotation(index)) = payload.take() {
                        let (source, _, compact_opening) = &mut sources[index];
                        if let Some(opening) = compact_opening {
                            source.finish_note(opening, &node.span);
                        }
                    }
                }
                Command::TextLine(line) => {
                    let text = match payload {
                        Some(Payload::Annotation(index)) => {
                            let (source, literal, compact_opening) = &mut sources[index];
                            if let Some(opening) = compact_opening {
                                source.append_note_line(line, &node.span, opening);
                            } else {
                                source.append_payload_line(line, &node.span);
                            }
                            *literal |= jaws_payload;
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
        if jaws_payload
            || ast.expanded.creole && !matches!(node.kind, NodeKind::Shared(Command::TextLine(_)))
        {
            continue;
        }
        let association = match &node.kind {
            NodeKind::Declaration(item) => item.alias.as_deref().or(Some(&item.name)),
            NodeKind::Sequence(crate::ast::sequence::Command::Participant(item)) => {
                item.alias.as_deref().or(Some(&item.name))
            }
            NodeKind::Shared(Command::Link { target }) => {
                if resolve(node, target).is_none() {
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
        for (start, end, kind) in tokens {
            let base = node.span.bytes().start;
            if let TextReferenceKind::Link { target, label } = &kind {
                if let Some(id) = association
                    .and_then(|name| resolve(node, name))
                    .filter(|_| outside_quoted_name(&line[..start]))
                {
                    if let Some(link) = https_link(target, label.clone()) {
                        presentation.object_links.push((id, link));
                    }
                }
            }
            let expanded = ast.expanded.text().span(base + start..base + end).unwrap();
            let source = ast.expanded.exact_authored_span(&expanded);
            presentation.references.push(TextReference {
                kind,
                authored: line[start..end].to_owned(),
                expanded,
                source,
                origin: origin.clone(),
                owner: association.map(str::to_owned),
            });
        }
    }
    let mut literal_sources = Vec::new();
    for (annotation, (source, literal, compact_opening)) in
        presentation.annotations.iter_mut().zip(sources)
    {
        if literal {
            annotation.display.clone_from(&annotation.text);
            annotation.rich = Some(source.parse_literal());
            continue;
        }
        let compact_side = compact_opening.is_some();
        let rich = if compact_side {
            annotation.text.clone_from(&source.text);
            source.parse_multiline_note()
        } else {
            source.parse(true)
        };
        let mut has_code = false;
        for block in &rich.blocks {
            if let RichBlock::Code(lines) = &block.value {
                has_code = true;
                literal_sources.extend(lines.iter().flat_map(|line| {
                    line.origins
                        .iter()
                        .filter_map(|origin| origin.expanded.as_ref().map(|span| span.bytes()))
                }));
            }
        }
        let compact_display;
        let label = if compact_side {
            compact_display = crate::creole::note_lines(&annotation.text)
                .collect::<Vec<_>>()
                .join("\n");
            &compact_display
        } else if has_code {
            &source.text
        } else {
            &annotation.text
        };
        let mut tail = 0;
        if has_code {
            for range in crate::creole::literal_code_ranges(label, compact_side) {
                append_annotation_display(
                    &mut annotation.display,
                    &mut annotation.links,
                    &label[tail..range.start],
                    !compact_side,
                );
                annotation.display.push_str(&label[range.clone()]);
                tail = range.end;
            }
        }
        append_annotation_display(
            &mut annotation.display,
            &mut annotation.links,
            &label[tail..],
            !compact_side,
        );
        if crate::creole::styled(&rich, &annotation.text) {
            annotation.rich = Some(rich);
        }
    }
    literal_sources.sort_unstable_by_key(|range| range.start);
    presentation.references.retain(|reference| {
        let range = reference.expanded.bytes();
        let index = literal_sources.partition_point(|literal| literal.start <= range.start);
        index == 0 || literal_sources[index - 1].end < range.end
    });
}

fn append_annotation_display(
    display: &mut String,
    links: &mut Vec<InlineLink>,
    text: &str,
    breaks: bool,
) {
    let offset = display.len();
    let part = display_with_references(
        text,
        breaks,
        |_, _| {},
        |range, link| {
            links.push(InlineLink {
                range: offset + range.start..offset + range.end,
                link,
            });
        },
    );
    display.push_str(&part);
}

pub(crate) fn annotations<'a>(ast: &'a Ast<'_>) -> impl Iterator<Item = &'a crate::ast::Node> {
    ast.nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Shared(Command::Annotation { .. })))
}

pub(crate) struct NoteAliases<'a> {
    aliases: std::collections::HashMap<&'a str, usize>,
}

pub(crate) struct NoteLink<'a> {
    pub annotation: usize,
    pub target: &'a str,
    pub placement: &'static str,
}

impl<'a> NoteAliases<'a> {
    pub fn new(ast: &'a Ast<'_>) -> Self {
        Self {
            aliases: annotations(ast)
                .enumerate()
                .filter_map(|(index, node)| {
                    let NodeKind::Shared(Command::Annotation {
                        binding: NoteBinding::Alias(alias),
                        ..
                    }) = &node.kind
                    else {
                        return None;
                    };
                    Some((alias.as_str(), index))
                })
                .collect(),
        }
    }

    /// Identify a plain dotted attachment before family lowering can turn its
    /// named note endpoint into a semantic entity or relation.
    pub fn link(
        &self,
        left: &'a str,
        right: &'a str,
        arrow: &str,
        sideways: bool,
    ) -> Option<NoteLink<'a>> {
        let vertical = match arrow {
            "." => sideways,
            ".." => !sideways,
            _ => return None,
        };
        let (annotation, target, first) = match (self.aliases.get(left), self.aliases.get(right)) {
            (Some(&index), None) => (index, right, true),
            (None, Some(&index)) => (index, left, false),
            _ => return None,
        };
        let placement = match (vertical, first) {
            (true, true) => "top",
            (true, false) => "bottom",
            (false, true) => "left",
            (false, false) => "right",
        };
        Some(NoteLink {
            annotation,
            target,
            placement,
        })
    }
}

impl NoteLink<'_> {
    pub fn bind<Id: Copy + PartialEq>(
        &self,
        presentation: &mut DocumentPresentation<Id>,
        target: Id,
    ) {
        let annotation = &mut presentation.annotations[self.annotation];
        if annotation.placement.is_empty() {
            annotation.placement = self.placement.to_owned();
        }
        if !annotation.targets.contains(&target) {
            annotation.targets.push(target);
        }
    }
}

pub(crate) fn bind_recent_entity_notes<Id: Copy>(
    ast: &Ast,
    presentation: &mut DocumentPresentation<Id>,
    entities: &std::collections::BTreeMap<usize, Id>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for (index, node) in annotations(ast).enumerate() {
        let NodeKind::Shared(Command::Annotation {
            kind: AnnotationKind::Note,
            binding: NoteBinding::Default | NoteBinding::BracedEntity,
            placement,
            targets,
            ..
        }) = &node.kind
        else {
            continue;
        };
        if !targets.is_empty() || !matches!(placement.as_str(), "left" | "right" | "top" | "bottom")
        {
            continue;
        }
        if let Some((_, &target)) = entities.range(..node.span.bytes().start).next_back() {
            presentation.annotations[index].targets.push(target);
        } else {
            let origin = ast.expanded.origin(&node.span).unwrap();
            diagnostics.push(Diagnostic::located(
                DiagnosticKind::Resolution,
                "Side note has no preceding entity",
                origin.location().clone(),
            ));
        }
    }
}

pub(crate) fn bind_relationship_notes<Id>(
    ast: &Ast,
    presentation: &mut DocumentPresentation<Id>,
    relationships: &std::collections::BTreeMap<usize, usize>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for (index, node) in annotations(ast).enumerate() {
        let NodeKind::Shared(Command::Annotation {
            binding: NoteBinding::Relationship,
            ..
        }) = &node.kind
        else {
            continue;
        };
        if let Some((_, &relation)) = relationships.range(..node.span.bytes().start).next_back() {
            presentation.relationship_notes.insert(index, relation);
        } else {
            let origin = ast.expanded.origin(&node.span).unwrap();
            diagnostics.push(Diagnostic::located(
                DiagnosticKind::Resolution,
                "Relationship note has no preceding relationship",
                origin.location().clone(),
            ));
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
    display_with_references(label, true, |_, _| {}, |_, _| {})
}

fn display_with_references(
    label: &str,
    backslash_breaks: bool,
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
        } else if let Some(tail) = input.strip_prefix("<br>").or_else(|| {
            backslash_breaks
                .then(|| input.strip_prefix(r"\n"))
                .flatten()
        }) {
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
                true,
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
