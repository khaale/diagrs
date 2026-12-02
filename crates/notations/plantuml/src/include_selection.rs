use std::ops::Range;

use diagrs_core::{SourceFile, SourceSpan};

use crate::{
    document::{lines, uml_header},
    sprites, Dialect,
};

#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) enum SelectionKey {
    Whole,
    Body(usize),
    Subpart(String),
}

pub(super) struct Selection {
    pub key: SelectionKey,
    pub ranges: Vec<Range<usize>>,
}

pub(super) fn block(file: &SourceFile, suffix: Option<&str>) -> Option<Selection> {
    let index = suffix
        .filter(|value| value.bytes().all(|byte| byte.is_ascii_digit()))
        .map(str::parse::<usize>);
    let mut frames = 0;
    let mut opening = None;
    let mut artwork = None;
    for (text, span, next) in lines(file, file.full_span()) {
        if text.jaws_payload || sprites::literal_line(&mut artwork, &text) {
            continue;
        }
        if let Some(header) = uml_header(&text) {
            if !text.uml_opening_before_comments {
                continue;
            }
            let selected = match (&index, suffix) {
                (Some(Ok(index)), _) => *index == frames,
                (None, Some(name)) => header_id(header) == Some(name),
                (None, None) => frames == 0,
                (Some(Err(_)), _) => false,
            };
            frames += 1;
            opening = Some((next, selected));
        } else if Dialect::Uml.closes(text.split_whitespace().next().unwrap_or_default()) {
            if let Some((start, true)) = opening.take() {
                return Some(Selection {
                    key: SelectionKey::Body(start),
                    ranges: std::iter::once(start..span.bytes().start).collect(),
                });
            }
        }
    }
    (frames == 0 && suffix.is_none()).then(|| Selection {
        key: SelectionKey::Whole,
        ranges: std::iter::once(0..file.text().len()).collect(),
    })
}

fn header_id(header: &str) -> Option<&str> {
    let (attributes, _) = header.strip_prefix('(')?.split_once(')')?;
    attributes.split(',').find_map(|attribute| {
        let (key, value) = attribute.trim().split_once('=')?;
        (key.trim() == "id").then_some(value.trim())
    })
}

pub(super) fn subpart_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

pub(super) fn subpart(file: &SourceFile, name: &str) -> Result<Option<Selection>, SourceSpan> {
    let mut artwork = None;
    let mut start = None;
    let mut ranges = Vec::new();
    for (text, span, next) in lines(file, file.full_span()) {
        if text.jaws_payload || sprites::literal_line(&mut artwork, &text) {
            continue;
        }
        let text: &str = &text;
        let (keyword, argument) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        match keyword {
            "!startsub" => {
                let argument = argument.trim();
                if !subpart_name(argument) {
                    return Err(span);
                }
                if let Some(start) = start {
                    ranges.push(start..span.bytes().start);
                }
                // External selection continues through a differently named opener
                // until the first end marker, as in the pinned reader.
                start = (start.is_some() || argument == name).then_some(next);
            }
            "!endsub" => {
                if let Some(start) = start.take() {
                    ranges.push(start..span.bytes().start);
                }
            }
            _ => {}
        }
    }
    if let Some(start) = start {
        ranges.push(start..file.text().len());
    }
    Ok((!ranges.is_empty()).then(|| Selection {
        key: SelectionKey::Subpart(name.to_owned()),
        ranges,
    }))
}
