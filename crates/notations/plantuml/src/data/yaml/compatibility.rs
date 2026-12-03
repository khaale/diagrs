use std::ops::Range;

use saphyr_parser::{Event, Parser, ScalarStyle};

use super::Input;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Key,
    Value,
}

struct Candidate {
    range: Range<usize>,
    role: Role,
}

// A successful standard parse takes precedence. On rejection, ask
// Saphyr which candidate ranges it can tokenize as complete block scalars.
// Only those substitutions are carried into the actual parse.
pub(super) fn confirm(input: &Input<'_>) -> Vec<Range<usize>> {
    let mut offset = 0;
    let candidates: Vec<_> = input
        .body
        .split_inclusive('\n')
        .flat_map(|line| {
            let at = offset;
            offset += line.len();
            candidates(line).map(move |candidate| Candidate {
                range: at + candidate.range.start..at + candidate.range.end,
                role: candidate.role,
            })
        })
        .collect();
    if candidates.is_empty() {
        return Vec::new();
    }

    let mut probe = input.body.to_owned();
    for candidate in &candidates {
        mask(&mut probe, &candidate.range);
    }

    let mut confirmed = Vec::new();
    let mut containers: Vec<Container> = Vec::new();
    for item in Parser::new_from_iter(probe.chars()) {
        let Ok((event, span)) = item else { break };
        let start = input.offset(span.start);
        let role = containers
            .last()
            .and_then(|container| (!container.flow).then_some(container.next));
        if matches!(event, Event::Scalar(_, ScalarStyle::Plain, 0, None)) {
            if let Ok(index) = candidates.binary_search_by_key(&start, |c| c.range.start) {
                let candidate = &candidates[index];
                if role == Some(candidate.role) && candidate.range.end == input.offset(span.end) {
                    confirmed.push(candidate.range.clone());
                }
            }
        }
        match event {
            Event::SequenceEnd | Event::MappingEnd => {
                containers.pop();
            }
            Event::SequenceStart(..) | Event::MappingStart(..) => {
                if containers.len() >= super::super::MAX_DATA_DEPTH {
                    break;
                }
                let flow = containers.last().is_some_and(|c| c.flow)
                    || input.body[start..].starts_with(['{', '[']) && span.start != span.end;
                advance(&mut containers);
                let mapping = matches!(event, Event::MappingStart(..));
                containers.push(Container {
                    flow,
                    mapping,
                    next: if mapping { Role::Key } else { Role::Value },
                });
            }
            Event::Scalar(..) | Event::Alias(_) => advance(&mut containers),
            _ => {}
        }
    }
    confirmed
}

struct Container {
    flow: bool,
    mapping: bool,
    next: Role,
}

fn advance(containers: &mut [Container]) {
    if let Some(container) = containers.last_mut().filter(|c| c.mapping) {
        container.next = match container.next {
            Role::Key => Role::Value,
            Role::Value => Role::Key,
        };
    }
}

pub(super) fn normalize(body: &str, ranges: &[Range<usize>]) -> String {
    let mut normalized = body.to_owned();
    for range in ranges {
        mask(&mut normalized, range);
    }
    normalized
}

fn mask(body: &mut String, range: &Range<usize>) {
    // Both extension tokens begin with ASCII punctuation. A same-width
    // replacement preserves both Saphyr character markers and UTF-8 bytes.
    body.replace_range(range.start..range.start + 1, "x");
}

// Framing only needs scalar style and spans. Same-width substitutions inside
// quoted or block scalars leave those spans intact. Read lazily so examining
// one YAML block does not scan or copy the rest of the PlantUML document.
pub(super) fn framing_chars(body: &str) -> impl Iterator<Item = char> + '_ {
    body.split_inclusive('\n').flat_map(|line| {
        let [bracket, percent] = line_candidates(line);
        line.char_indices().map(move |(offset, ch)| {
            if bracket
                .as_ref()
                .is_some_and(|candidate| offset == candidate.range.start)
                || percent
                    .as_ref()
                    .is_some_and(|candidate| offset == candidate.range.start)
            {
                'x'
            } else {
                ch
            }
        })
    })
}

fn candidates(line: &str) -> impl Iterator<Item = Candidate> {
    line_candidates(line).into_iter().flatten()
}

fn line_candidates(line: &str) -> [Option<Candidate>; 2] {
    [
        bracket_text(line),
        bare_percent(line).map(|range| Candidate {
            range,
            role: Role::Value,
        }),
    ]
}

fn bracket_text(line: &str) -> Option<Candidate> {
    let line = line.trim_end_matches(['\r', '\n']);
    let mut text = line.trim_start_matches(' ');
    let mut item = false;
    while let Some(rest) = text
        .strip_prefix('-')
        .filter(|rest| rest.starts_with([' ', '\t']))
    {
        text = rest.trim_start_matches([' ', '\t']);
        item = true;
    }
    let (prefix, suffix) = text.strip_prefix('[')?.split_once(']')?;
    if prefix.contains(['[', '{', '}', '\'', '"']) {
        return None;
    }
    let start = line.len() - text.len();
    let prefix_len = text.len() - suffix.len();
    let suffix = suffix
        .match_indices('#')
        .find(|(at, _)| suffix[..*at].ends_with([' ', '\t']))
        .map_or(suffix, |(at, _)| &suffix[..at]);
    let separator = suffix
        .match_indices(':')
        .find(|(at, _)| suffix[*at + 1..].starts_with([' ', '\t']) || *at + 1 == suffix.len())
        .map(|(at, _)| at);
    let tail = &suffix[..separator.unwrap_or(suffix.len())];
    let trimmed = tail.trim_end_matches([' ', '\t']);
    // A delimiter immediately after the prefix can belong to a multiline
    // flow collection. Punctuation inside the remaining block text is data.
    let label = trimmed.trim_start_matches([' ', '\t']);
    if label.is_empty() || label.starts_with([',', ']', '}', ':']) {
        return None;
    }
    let role = match separator {
        Some(_) => Role::Key,
        None if item => Role::Value,
        None => return None,
    };
    Some(Candidate {
        range: start..start + prefix_len + trimmed.len(),
        role,
    })
}

fn bare_percent(line: &str) -> Option<Range<usize>> {
    line.match_indices('%').find_map(|(at, _)| {
        let prefix = &line[..at];
        let tail = &line[at + 1..];
        let prefix_end = prefix.trim_end_matches([' ', '\t']);
        if prefix == prefix_end && !prefix.is_empty()
            || !(prefix_end.is_empty() || prefix_end.ends_with([':', '-']))
        {
            return None;
        }
        let rest = tail.trim_start_matches([' ', '\t']);
        (rest.trim_end_matches(['\r', '\n']).is_empty()
            || (rest.len() < tail.len() && rest.starts_with('#')))
        .then_some(at..at + 1)
    })
}
