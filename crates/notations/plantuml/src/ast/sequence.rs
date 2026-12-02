//! Typed syntax for the sequence commands supported by the PlantUML frontend.

use diagrs_core::{Diagnostic, DiagnosticKind, ExpansionSpan};
use diagrs_sequence::{ActivationKind, ArrowHead, FragmentKind, LineStyle, ParticipantKind, Side};

use super::{after_link, name_token, Failure, Node, NodeKind, Syntax, Unsupported};
use crate::ExpandedBlock;

#[derive(Debug)]
pub enum Command {
    Participant(Declaration),
    Message(Message),
    Delay {
        label: Option<String>,
        label_span: Option<ExpansionSpan>,
    },
    Return {
        label: Option<String>,
        color: Option<String>,
        parallel: bool,
    },
    Activation {
        participant: String,
        kind: ActivationKind,
    },
    Autonumber(u32),
    Alt(Option<String>),
    Opt(Option<String>),
    Else(Option<String>),
    Fragment {
        kind: FragmentKind,
        title: Option<String>,
        branch: BranchHeader,
        tab_color: Option<String>,
    },
    Branch {
        also: bool,
        header: BranchHeader,
    },
    End,
    Teoz(bool),
}

#[derive(Debug)]
pub struct BranchHeader {
    pub label: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug)]
pub struct Declaration {
    pub kind: ParticipantKind,
    pub name: String,
    pub alias: Option<String>,
    pub stereotypes: Vec<String>,
    pub color: Option<String>,
}

#[derive(Debug)]
pub enum Endpoint {
    Named(String),
    External(Side),
}

#[derive(Debug)]
pub struct Message {
    /// Endpoints as written, before applying arrow direction.
    pub left: Endpoint,
    pub right: Endpoint,
    pub arrow: String,
    pub arrow_span: ExpansionSpan,
    pub color: Option<String>,
    pub points_left: bool,
    pub line: LineStyle,
    pub head: ArrowHead,
    pub parallel_marker: Option<ExpansionSpan>,
    pub changes: Vec<ActivationKind>,
    pub label: Option<String>,
}

fn is_teoz(line: &str) -> bool {
    let mut words = line.split_whitespace();
    words.next() == Some("!pragma")
        && words
            .next()
            .is_some_and(|word| word.eq_ignore_ascii_case("teoz"))
}

pub(super) fn is_message(line: &str) -> bool {
    message_parts(line).is_some()
}

fn delay_body(line: &str) -> Option<&str> {
    let tail = line
        .strip_prefix("...")
        .or_else(|| line.strip_prefix('…'))?;
    if tail.is_empty() {
        return Some(tail);
    }
    tail.strip_suffix("...")
        .or_else(|| tail.strip_suffix('…'))
        .map(str::trim)
}

// Resolve ambiguous family evidence with the full sequence message grammar.
pub(super) fn is_supported_message(
    expanded: &ExpandedBlock,
    span: &ExpansionSpan,
    line: &str,
) -> bool {
    message_parts(line)
        .is_some_and(|parts| message(expanded, span.bytes().start, line, parts).is_ok())
}

pub(super) fn parse(expanded: &ExpandedBlock, nodes: Vec<Node>) -> Vec<Node> {
    let mut unsupported_groups = 0;
    nodes
        .into_iter()
        .map(|node| {
            let index = expanded.origin_map().partition_point(|entry| entry.expanded.bytes().end < node.span.bytes().end);
            let entry = &expanded.origin_map()[index];
            if entry.diagnostic.is_some() || matches!(&node.kind,
                NodeKind::Sequence(_) | NodeKind::Shared(_) | NodeKind::StyleStart | NodeKind::StyleEnd |
                NodeKind::StyleSelectorStart(_) | NodeKind::StyleSelectorEnd |
                NodeKind::StyleProperty { .. }) {
                return node;
            }
            let line = expanded.text.slice(&node.span).unwrap();
            let keyword = keyword(line);
            let message_like = is_message(line);
            if matches!(&node.kind, NodeKind::Recovery { diagnostic } if diagnostic.message == "Unclosed shared command") {
                return node;
            }
            let result = if unsupported_group(&keyword) && !message_like {
                unsupported_groups += 1;
                Err((Unsupported, "Unsupported sequence fragment"))
            } else if unsupported_groups > 0 {
                if fragment_kind(&keyword).is_some() && !message_like {
                    unsupported_groups += 1;
                } else if keyword == "end" && !message_like {
                    unsupported_groups -= 1;
                }
                Err((Unsupported, "Content of an unsupported sequence fragment"))
            } else if matches!(node.kind, NodeKind::LayoutRequest(_)) {
                return node;
            } else {
                command(expanded, &node.span, line, &keyword)
            };
            let kind = match result {
                Ok(command) => NodeKind::Sequence(command),
                Err((kind, message)) => NodeKind::Recovery {
                    diagnostic: Diagnostic::located(kind, message, entry.origin.location().clone()),
                },
            };
            Node {
                span: node.span,
                kind,
                multiline: node.multiline,
            }
        })
        .collect()
}

fn keyword(line: &str) -> String {
    let word = line.split_whitespace().next().unwrap_or_default();
    if let Some((head, _)) = word.split_once('#') {
        let head = head.to_ascii_lowercase();
        if fragment_kind(&head).is_some() {
            return head;
        }
    }
    word.to_ascii_lowercase()
}

fn unsupported_group(keyword: &str) -> bool {
    matches!(keyword, "break" | "critical" | "par2" | "partition")
}

fn fragment_kind(keyword: &str) -> Option<FragmentKind> {
    Some(match keyword {
        "alt" => FragmentKind::Alternative,
        "opt" => FragmentKind::Optional,
        "loop" => FragmentKind::Loop,
        "group" => FragmentKind::Group,
        "par" => FragmentKind::Parallel,
        _ => return None,
    })
}

fn color_prefix(input: &str) -> (Option<String>, &str) {
    let (token, rest) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
    if token.strip_prefix('#').is_some_and(color_word) {
        (Some(token.to_owned()), rest.trim_start())
    } else {
        (None, input)
    }
}

fn command(
    expanded: &ExpandedBlock,
    span: &ExpansionSpan,
    line: &str,
    keyword: &str,
) -> Result<Command, Failure> {
    if let Some(label) = delay_body(line) {
        let label_span = if label.is_empty() {
            None
        } else {
            let before_close = line
                .strip_suffix("...")
                .or_else(|| line.strip_suffix('…'))
                .unwrap();
            let end = span.bytes().start + before_close.trim_end().len();
            expanded.text().span(end - label.len()..end)
        };
        return Ok(Command::Delay {
            label: nonempty(label),
            label_span,
        });
    }
    let candidate =
        message_parts(line).map(|parts| message(expanded, span.bytes().start, line, parts));
    if let Some(Ok(message)) = candidate {
        return Ok(Command::Message(message));
    }
    if let Some(participant) = deactivation_shorthand(line) {
        return Ok(Command::Activation {
            participant,
            kind: ActivationKind::End,
        });
    }
    let (parallel, return_line) = line
        .strip_prefix('&')
        .map_or((false, line), |tail| (true, tail.trim_start()));
    if return_line
        .get(..6)
        .is_some_and(|word| word.eq_ignore_ascii_case("return"))
        && (return_line.len() == 6 || return_line[6..].starts_with(char::is_whitespace))
    {
        let body = return_line[6..].trim_start();
        let (color, label) = body
            .split_once(char::is_whitespace)
            .filter(|(token, _)| token.strip_prefix('#').is_some_and(color_word))
            .map_or((None, body), |(color, label)| {
                (Some(color.to_owned()), label.trim_start())
            });
        return Ok(Command::Return {
            label: nonempty(label),
            color,
            parallel,
        });
    }
    let rest = line[keyword.len()..].trim_start();
    if let Some(kind) = participant_kind(keyword) {
        return declaration(kind, rest).map(Command::Participant);
    }
    if let Some(kind) = fragment_kind(keyword) {
        let (tab_color, rest) = if line[keyword.len()..].starts_with('#') {
            color_prefix(rest)
        } else {
            (None, rest)
        };
        let (color, mut rest) = color_prefix(rest);
        let title = if kind == FragmentKind::Group && !rest.is_empty() {
            let (title, guard) = rest
                .strip_suffix(']')
                .and_then(|text| text.rsplit_once('['))
                .filter(|(title, _)| !title.ends_with('['))
                .unwrap_or((rest, ""));
            rest = guard;
            Some(title.trim_end().to_owned())
        } else {
            None
        };
        if color.is_none() && tab_color.is_none() {
            match kind {
                FragmentKind::Alternative => return Ok(Command::Alt(nonempty(rest))),
                FragmentKind::Optional => return Ok(Command::Opt(nonempty(rest))),
                _ => {}
            }
        }
        return Ok(Command::Fragment {
            kind,
            title,
            branch: BranchHeader {
                label: nonempty(rest),
                color,
            },
            tab_color,
        });
    }
    match keyword {
        "activate" | "deactivate" => {
            let (participant, tail) = named(rest)?;
            if !tail.is_empty() {
                return Err((Unsupported, "Unsupported activation suffix"));
            }
            let kind = if keyword == "activate" {
                ActivationKind::Start
            } else {
                ActivationKind::End
            };
            Ok(Command::Activation { participant, kind })
        }
        "autonumber" => {
            let start = if rest.is_empty() {
                1
            } else {
                rest.parse()
                    .map_err(|_| (Unsupported, "Unsupported autonumber syntax"))?
            };
            Ok(Command::Autonumber(start))
        }
        "else" | "also" => {
            let (color, label) = color_prefix(rest);
            let also = keyword == "also";
            let label = nonempty(label);
            if !also && color.is_none() {
                Ok(Command::Else(label))
            } else {
                Ok(Command::Branch {
                    also,
                    header: BranchHeader { label, color },
                })
            }
        }
        "end" if rest.is_empty() => Ok(Command::End),
        "!pragma" if is_teoz(line) => {
            let value = rest.split_whitespace().nth(1).unwrap_or_default();
            if rest.split_whitespace().count() != 2 {
                return Err((Syntax, "Expected !pragma teoz true or false"));
            }
            match value.to_ascii_lowercase().as_str() {
                "true" => Ok(Command::Teoz(true)),
                "false" => Ok(Command::Teoz(false)),
                _ => Err((Syntax, "Expected !pragma teoz true or false")),
            }
        }
        _ => match candidate {
            Some(result) => result.map(Command::Message),
            None => {
                let kind = if matches!(
                    keyword,
                    "note"
                        | "skinparam"
                        | "title"
                        | "create"
                        | "destroy"
                        | "box"
                        | "ref"
                        | "hide"
                        | "show"
                        | "!pragma"
                ) {
                    Unsupported
                } else {
                    DiagnosticKind::Unrecognized
                };
                Err((kind, "Unsupported or unrecognized sequence command"))
            }
        },
    }
}

fn nonempty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

fn color_word(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

pub(super) fn is_participant_keyword(keyword: &str) -> bool {
    participant_kind(keyword).is_some()
}

pub(super) fn multiline_participant(
    keyword: &str,
    input: &str,
    payload: Option<String>,
) -> Option<Command> {
    let mut participant = declaration(participant_kind(keyword)?, input).ok()?;
    if let Some(payload) = payload {
        let name = std::mem::replace(&mut participant.name, payload);
        participant.alias.get_or_insert(name);
    }
    Some(Command::Participant(participant))
}

fn participant_kind(keyword: &str) -> Option<ParticipantKind> {
    use ParticipantKind::*;
    Some(match keyword {
        "participant" => Participant,
        "actor" => Actor,
        "boundary" => Boundary,
        "control" => Control,
        "entity" => Entity,
        "database" => Database,
        "collections" => Collections,
        "queue" => Queue,
        _ => return None,
    })
}

pub(super) fn deactivation_shorthand(line: &str) -> Option<String> {
    let (participant, tail) = named(line).ok()?;
    (tail == "--").then_some(participant)
}

fn named(input: &str) -> Result<(String, &str), Failure> {
    if input.starts_with('[') {
        return Err((Unsupported, "Unsupported sequence participant reference"));
    }
    let (name, tail) =
        name_token(input).map_err(|_| (Syntax, "Expected a sequence participant"))?;
    Ok((name.to_owned(), tail))
}

fn declaration(kind: ParticipantKind, rest: &str) -> Result<Declaration, Failure> {
    let (first, mut tail) = named(rest)?;
    let mut name = first;
    let mut alias = None;
    let mut stereotypes = Vec::new();
    let mut color = None;
    while !tail.is_empty() {
        if let Some((_, suffix)) = tail
            .split_once(char::is_whitespace)
            .filter(|(keyword, _)| keyword.eq_ignore_ascii_case("as"))
        {
            let suffix = suffix.trim_start();
            let (second, after) = named(suffix)?;
            if alias.is_some() || (rest.starts_with('"') && suffix.starts_with('"')) {
                return Err((Syntax, "Expected one unquoted participant alias"));
            }
            if suffix.starts_with('"') {
                alias = Some(std::mem::replace(&mut name, second));
            } else {
                alias = Some(second);
            }
            tail = after;
        } else if let Some(suffix) = tail.strip_prefix("<<") {
            let (role, after) = suffix
                .split_once(">>")
                .ok_or((Syntax, "Unclosed stereotype"))?;
            stereotypes.push(role.trim().to_owned());
            tail = after.trim_start();
        } else if let Some(after) = after_link(tail) {
            tail = after;
        } else if let Some(suffix) = tail.strip_prefix('#') {
            let end = suffix.find(char::is_whitespace).unwrap_or(suffix.len());
            color = Some(tail[..end + 1].to_owned());
            tail = suffix[end..].trim_start();
        } else {
            return Err((Unsupported, "Unsupported participant suffix"));
        }
    }
    Ok(Declaration {
        kind,
        name,
        alias,
        stereotypes,
        color,
    })
}

struct MessageParts<'a> {
    left: Endpoint,
    arrow_input: &'a str,
    parallel: bool,
}

fn message_parts(line: &str) -> Option<MessageParts<'_>> {
    let mut input = line;
    let parallel = input.starts_with('&');
    if parallel {
        input = input[1..].trim_start();
    }
    let (left, arrow_input) = if let Some(tail) = input.strip_prefix('[') {
        (Endpoint::External(Side::Left), tail)
    } else {
        let (name, tail) = named(input).ok()?;
        (Endpoint::Named(name), tail)
    };
    let points_left = arrow_input.starts_with('<');
    let body = arrow_input.trim_start_matches('<');
    if !(points_left && body.starts_with("[#")
        || body
            .strip_prefix('-')
            .is_some_and(|tail| points_left || tail.starts_with(['-', '>', '[', '/', '\\'])))
    {
        return None;
    }
    Some(MessageParts {
        left,
        arrow_input,
        parallel,
    })
}

fn message(
    expanded: &ExpandedBlock,
    start: usize,
    line: &str,
    parts: MessageParts<'_>,
) -> Result<Message, Failure> {
    let arrow_input = parts.arrow_input;
    let left_heads = arrow_input.len() - arrow_input.trim_start_matches('<').len();
    let shaft = &arrow_input[left_heads..];
    let leading_dashes = shaft.len() - shaft.trim_start_matches('-').len();
    let after_dashes = &shaft[leading_dashes..];
    let (color, head) = if let Some(color) = after_dashes.strip_prefix("[#") {
        let (color, head) = color
            .split_once(']')
            .filter(|(color, _)| color_word(color))
            .ok_or((Unsupported, "Unsupported sequence arrow color"))?;
        (Some(format!("#{color}")), head)
    } else {
        (None, after_dashes)
    };
    let trailing_dashes = head.len() - head.trim_start_matches('-').len();
    let head = &head[trailing_dashes..];
    let right_heads = head.len() - head.trim_start_matches('>').len();
    let dashes = leading_dashes + trailing_dashes;
    if !matches!((left_heads, right_heads), (1 | 2, 0) | (0, 1 | 2)) || dashes == 0 {
        return Err((Unsupported, "Unsupported sequence arrow"));
    }
    let arrow_bytes = arrow_input.len() - head.len() + right_heads;
    let tail = &arrow_input[arrow_bytes..];
    let (right, tail, right_external) = if let Some(tail) = tail.strip_prefix(']') {
        (Endpoint::External(Side::Right), tail.trim_start(), true)
    } else {
        let (name, tail) = named(tail.trim_start())?;
        (Endpoint::Named(name), tail, false)
    };
    let left_external = matches!(parts.left, Endpoint::External(_));
    if left_external && right_external {
        return Err((Syntax, "A sequence message requires a participant"));
    }
    use ActivationKind::{End, Start};
    let (changes, tail) = [
        ("++--", &[Start, End][..]),
        ("--++", &[End, Start][..]),
        ("++", &[Start][..]),
        ("--", &[End][..]),
    ]
    .into_iter()
    .find_map(|(token, changes)| {
        tail.strip_prefix(token)
            .map(|rest| (changes.to_vec(), rest.trim_start()))
    })
    .unwrap_or_else(|| (Vec::new(), tail));
    if !changes.is_empty() && (left_external || right_external) {
        return Err((
            Unsupported,
            "Inline activation on an external message is outside the supported subset",
        ));
    }
    let label = if tail.is_empty() {
        None
    } else if let Some(label) = tail.strip_prefix(':') {
        Some(label.trim().replace("\\n", "\n"))
    } else {
        return Err((Unsupported, "Unsupported sequence message suffix"));
    };
    let arrow_start = start + line.len() - arrow_input.len() - usize::from(left_external);
    let arrow_end =
        arrow_start + arrow_bytes + usize::from(left_external) + usize::from(right_external);
    let arrow_span = expanded.text.span(arrow_start..arrow_end).unwrap();
    Ok(Message {
        left: parts.left,
        right,
        arrow: expanded.text.slice(&arrow_span).unwrap().to_owned(),
        arrow_span,
        color,
        points_left: left_heads > 0,
        line: if dashes == 1 {
            LineStyle::Solid
        } else {
            LineStyle::Dashed
        },
        head: if left_heads + right_heads == 2 {
            ArrowHead::Open
        } else {
            ArrowHead::Filled
        },
        parallel_marker: parts
            .parallel
            .then(|| expanded.text.span(start..start + 1).unwrap()),
        changes,
        label,
    })
}
