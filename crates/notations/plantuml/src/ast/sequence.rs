//! Typed syntax for the sequence commands supported by the PlantUML frontend.

use diagrs_core::{Diagnostic, DiagnosticKind, ExpansionSpan};
use diagrs_sequence::{
    ActivationKind, ArrowDetails, ArrowHead, ArrowMark, ArrowPart, FragmentKind, LineStyle,
    ParticipantKind, Side,
};

use super::{after_link, name_token, Failure, Node, NodeKind, Syntax, Unsupported};
use crate::ExpandedBlock;

pub use super::sequence_numbering::{
    Command as NumberingCommand, Counter as NumberingCounter, Format as NumberingFormat,
};

#[derive(Debug)]
pub enum Command {
    Participant(Declaration),
    CreateParticipant(Declaration),
    Message(Message),
    Delay {
        label: Option<String>,
        label_span: Option<ExpansionSpan>,
    },
    Divider {
        label: String,
        label_span: ExpansionSpan,
    },
    Return {
        label: Option<String>,
        color: Option<String>,
        parallel: bool,
    },
    Activation {
        participant: String,
        kind: ActivationKind,
        colors: [Option<String>; 2],
    },
    Autonumber(NumberingCommand),
    Autoactivate(bool),
    DeactivateCurrent,
    Alt(Option<String>),
    Opt(Option<String>),
    Else(Option<String>),
    Fragment {
        kind: FragmentKind,
        title: Option<String>,
        branch: BranchHeader,
        tab_color: Option<String>,
        parallel: bool,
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
    Aliased { name: String, alias: String },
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
    pub(crate) style: crate::styles::connector::ConnectorStyle,
    pub points_left: bool,
    pub line: LineStyle,
    pub head: ArrowHead,
    pub arrow_details: ArrowDetails,
    pub life_color: Option<String>,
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

pub(super) fn divider_body(line: &str) -> Option<&str> {
    // The pinned grammar consumes exactly two equals signs on each side.
    Some(line.strip_prefix("==")?.strip_suffix("==")?.trim())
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
            let group_line = line.strip_prefix('&').map(str::trim_start).unwrap_or(line);
            let keyword = keyword(group_line);
            let group_command = is_fragment_command(&keyword);
            let keyword = if group_command { keyword } else { self::keyword(line) };
            if matches!(&node.kind, NodeKind::Recovery { diagnostic } if diagnostic.message == "Unclosed shared command") {
                return node;
            }
            let result = if matches!(node.kind, NodeKind::LayoutRequest(_)) {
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

fn is_fragment_command(keyword: &str) -> bool {
    fragment_kind(keyword).is_some() || matches!(keyword, "else" | "also" | "end")
}

fn fragment_kind(keyword: &str) -> Option<FragmentKind> {
    Some(match keyword {
        "alt" => FragmentKind::Alternative,
        "opt" => FragmentKind::Optional,
        "loop" => FragmentKind::Loop,
        "group" => FragmentKind::Group,
        "par" => FragmentKind::Parallel,
        "par2" => FragmentKind::Parallel2,
        "break" => FragmentKind::Break,
        "critical" => FragmentKind::Critical,
        "partition" => FragmentKind::Partition,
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

fn group_header(input: &str) -> Option<(&str, &str)> {
    let tail = input.strip_suffix(']')?;
    let mut unscanned = tail;
    loop {
        let start = unscanned.find('[')?;
        let opening = &unscanned[start..];
        if let Some((_, rest)) = opening
            .strip_prefix("[[")
            .and_then(|link| link.split_once("]]"))
        {
            unscanned = rest;
        } else if opening.starts_with("[[") {
            return None;
        } else {
            let index = tail.len() - opening.len();
            return Some((tail[..index].trim_end(), &opening[1..]));
        }
    }
}

fn command(
    expanded: &ExpandedBlock,
    span: &ExpansionSpan,
    line: &str,
    keyword: &str,
) -> Result<Command, Failure> {
    if let Some(label) = divider_body(line) {
        let body = &line[2..line.len() - 2];
        let start = span.bytes().start + 2 + body.len() - body.trim_start().len();
        return Ok(Command::Divider {
            label: label.to_owned(),
            label_span: expanded.text().span(start..start + label.len()).unwrap(),
        });
    }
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
    if let Some((participant, kind, color)) = activation_shorthand(line) {
        return Ok(Command::Activation {
            participant,
            kind,
            colors: [color, None],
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
    let (parallel_fragment, command_line) = line
        .strip_prefix('&')
        .filter(|_| is_fragment_command(keyword))
        .map_or((false, line), |rest| (true, rest.trim_start()));
    let rest = command_line
        .get(keyword.len()..)
        .unwrap_or_default()
        .trim_start();
    if let Some(kind) = participant_kind(keyword) {
        return declaration(kind, rest).map(Command::Participant);
    }
    if let Some(kind) = fragment_kind(keyword) {
        let (tab_color, rest) = if command_line[keyword.len()..].starts_with('#') {
            color_prefix(rest)
        } else {
            (None, rest)
        };
        let (color, mut rest) = color_prefix(rest);
        let title = if kind == FragmentKind::Group && !rest.is_empty() {
            if let Some((title, guard)) = group_header(rest) {
                rest = guard;
                nonempty(title)
            } else {
                let title = nonempty(rest);
                rest = "";
                title
            }
        } else {
            None
        };
        if color.is_none() && tab_color.is_none() && !parallel_fragment {
            match kind {
                FragmentKind::Alternative => return Ok(Command::Alt(nonempty(rest))),
                FragmentKind::Optional => return Ok(Command::Opt(nonempty(rest))),
                _ => {}
            }
        }
        return Ok(Command::Fragment {
            kind,
            branch: BranchHeader {
                label: nonempty(rest).or_else(|| {
                    (kind == FragmentKind::Group && title.is_none()).then(|| "group".to_owned())
                }),
                color,
            },
            title,
            tab_color,
            parallel: parallel_fragment,
        });
    }
    match keyword {
        "deactivate" if rest.is_empty() => Ok(Command::DeactivateCurrent),
        "create"
            if rest
                .split_once(char::is_whitespace)
                .is_some_and(|(kind, _)| {
                    participant_kind(&kind.to_ascii_lowercase()).is_some()
                }) =>
        {
            let (kind, tail) = rest.split_once(char::is_whitespace).unwrap();
            declaration(
                participant_kind(&kind.to_ascii_lowercase()).unwrap(),
                tail.trim_start(),
            )
            .map(Command::CreateParticipant)
        }
        "activate" | "deactivate" | "create" | "destroy" => {
            let (participant, tail) = named(rest)?;
            let (fill, tail) = color_prefix(tail);
            let (stroke, tail) = color_prefix(tail);
            if !tail.is_empty() {
                return Err((Unsupported, "Unsupported activation suffix"));
            }
            let kind = match keyword {
                "activate" => ActivationKind::Start,
                "deactivate" => ActivationKind::End,
                "create" => ActivationKind::Create,
                _ => ActivationKind::Destroy,
            };
            Ok(Command::Activation {
                participant,
                kind,
                colors: [fill, stroke],
            })
        }
        "autoactivate" if rest.eq_ignore_ascii_case("on") => Ok(Command::Autoactivate(true)),
        "autoactivate" if rest.eq_ignore_ascii_case("off") => Ok(Command::Autoactivate(false)),
        "autonumber" => super::sequence_numbering::parse(rest).map(Command::Autonumber),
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
        "end" => Ok(Command::End),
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

pub(super) fn activation_shorthand(line: &str) -> Option<(String, ActivationKind, Option<String>)> {
    if line.starts_with('"') {
        return None;
    }
    let (participant, tail) = named(line).ok()?;
    let (kind, tail) = if let Some(tail) = tail.strip_prefix("++") {
        (ActivationKind::Start, tail)
    } else {
        (ActivationKind::End, tail.strip_prefix("--")?)
    };
    let (color, rest) = color_prefix(tail.trim_start());
    rest.is_empty().then_some((participant, kind, color))
}

fn named(input: &str) -> Result<(String, &str), Failure> {
    let name = if input.starts_with('"') {
        name_token(input).ok()
    } else {
        let end = input
            .find(|ch: char| !ch.is_alphanumeric() && !matches!(ch, '_' | '.' | '@'))
            .unwrap_or(input.len());
        (end > 0).then(|| (&input[..end], input[end..].trim_start()))
    };
    name.map(|(name, tail)| (name.to_owned(), tail))
        .ok_or((Syntax, "Expected a sequence participant"))
}

fn message_endpoint(input: &str) -> Result<(Endpoint, &str), Failure> {
    let (first, tail) = named(input)?;
    if let Some(after_as) = tail
        .get(..2)
        .filter(|word| word.eq_ignore_ascii_case("as"))
        .map(|_| tail[2..].trim_start())
    {
        let quoted = input.starts_with('"');
        let second_quoted = after_as.starts_with('"');
        if quoted && !second_quoted && tail[2..].starts_with(char::is_whitespace)
            || !quoted && second_quoted
        {
            let (second, tail) = named(after_as)?;
            let (name, alias) = if quoted {
                (first, second)
            } else {
                (second, first)
            };
            return Ok((Endpoint::Aliased { name, alias }, tail));
        }
    }
    Ok((Endpoint::Named(first), tail))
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
    let (parallel, input) = line
        .strip_prefix('&')
        .map_or((false, line), |tail| (true, tail.trim_start()));
    let (left, arrow_input) = if let Some(marker) = input
        .chars()
        .next()
        .filter(|ch| matches!(ch, '[' | ']' | '?'))
    {
        (
            Endpoint::External(if marker == ']' {
                Side::Right
            } else {
                Side::Left
            }),
            &input[1..],
        )
    } else if input.starts_with(['-', '<', '/', '\\']) {
        (Endpoint::External(Side::Left), input)
    } else {
        message_endpoint(input).ok()?
    };
    if !arrow_input.starts_with(['-', '<', '/', '\\', '[', '('])
        && !arrow_input
            .strip_prefix(['x', 'o'])
            .is_some_and(|tail| tail.starts_with(['-', '<', '/', '\\', '[']))
    {
        return None;
    }
    Some(MessageParts {
        left,
        arrow_input,
        parallel,
    })
}

#[derive(Default)]
struct Dressing {
    mark: ArrowMark,
    has_head: bool,
    circle: bool,
    part: ArrowPart,
}

impl Dressing {
    fn parse(input: &str, left: bool, decoration: bool) -> (Self, &str) {
        let (decoration_before, input) = if left && decoration {
            take_decoration(input)
        } else {
            (None, input)
        };
        let direction = if left { '<' } else { '>' };
        let (mark, part, rest) = if let Some(head) = input
            .chars()
            .next()
            .filter(|&ch| ch == direction || matches!(ch, '/' | '\\'))
        {
            let once = &input[1..];
            let (mark, rest) = once
                .strip_prefix(head)
                .map_or((ArrowMark::Filled, once), |rest| (ArrowMark::Open, rest));
            let part = match head {
                '/' if left => ArrowPart::Upper,
                '/' => ArrowPart::Lower,
                '\\' if left => ArrowPart::Lower,
                '\\' => ArrowPart::Upper,
                _ => ArrowPart::Full,
            };
            (mark, part, rest)
        } else {
            (ArrowMark::None, ArrowPart::Full, input)
        };
        let (decoration_after, rest) = if !left && decoration {
            take_decoration(rest)
        } else {
            (None, rest)
        };
        let symbol = decoration_before.or(decoration_after);
        let has_head = mark != ArrowMark::None;
        let mark = if symbol == Some('x') {
            ArrowMark::Cross
        } else {
            mark
        };
        (
            Self {
                mark,
                has_head,
                part,
                circle: symbol == Some('o'),
            },
            rest,
        )
    }
}

fn take_decoration(input: &str) -> (Option<char>, &str) {
    input
        .chars()
        .next()
        .filter(|ch| matches!(ch, 'o' | 'x'))
        .map_or((None, input), |ch| (Some(ch), &input[1..]))
}

fn inclination(input: &str) -> Option<(u32, &str)> {
    let (number, tail) = input.strip_prefix('(')?.split_once(')')?;
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some((number.parse::<i32>().ok()? as u32, tail))
}

fn message(
    expanded: &ExpandedBlock,
    start: usize,
    line: &str,
    parts: MessageParts<'_>,
) -> Result<Message, Failure> {
    let input = parts.arrow_input;
    let (left_inclination, dressing) = inclination(input)
        .filter(|(_, tail)| tail.starts_with('<'))
        .unwrap_or((0, input));
    let left_named = !matches!(parts.left, Endpoint::External(_));
    let before_arrow = &line[..line.len() - input.len()];
    let left_marker = (!left_named)
        .then(|| before_arrow.chars().last())
        .flatten()
        .filter(|ch| matches!(ch, '[' | ']' | '?'));
    let (left, shaft) = Dressing::parse(
        dressing,
        true,
        !left_named || before_arrow.ends_with(char::is_whitespace),
    );
    let shaft = if left.has_head {
        shaft.strip_prefix('_').unwrap_or(shaft)
    } else {
        shaft
    };
    let after_dashes = shaft.trim_start_matches('-');
    let leading_dashes = shaft.len() - after_dashes.len();
    use crate::styles::connector::ConnectorStyle;
    let (style, color, head) = if let Some((modifiers, head)) = after_dashes
        .strip_prefix('[')
        .and_then(|tail| tail.split_once(']'))
        .filter(|(_, head)| head.starts_with(['-', '>', '/', '\\', '_', 'x', 'o']) || left.has_head)
    {
        let style = ConnectorStyle::parse(modifiers, true)
            .ok_or((Unsupported, "Unsupported sequence arrow style"))?;
        let color = modifiers
            .split(',')
            .rev()
            .find(|value| value.starts_with('#'));
        (style, color.map(str::to_owned), head)
    } else {
        (ConnectorStyle::default(), None, after_dashes)
    };
    let trailing = head.trim_start_matches('-');
    let dashes = leading_dashes + head.len() - trailing.len();
    let right_input = trailing
        .strip_prefix('_')
        .filter(|rest| rest.starts_with('>'))
        .unwrap_or(trailing);
    let (right, tail) = Dressing::parse(
        right_input,
        false,
        right_input
            .trim_start_matches(['>', '/', '\\'])
            .strip_prefix(['o', 'x'])
            .is_some_and(|tail| {
                tail.starts_with(char::is_whitespace) || tail.starts_with([']', '[', '?'])
            }),
    );
    if dashes == 0
        || !(left.has_head
            || right.has_head
            || left.mark == ArrowMark::Cross
            || right.mark == ArrowMark::Cross)
    {
        return Err((Unsupported, "Unsupported sequence arrow"));
    }
    let (right_inclination, tail) = if right.has_head {
        inclination(tail).unwrap_or((0, tail))
    } else {
        (0, tail)
    };
    let slope = left_inclination + right_inclination;
    let arrow_bytes = input.len() - tail.len();
    let right_marker = tail
        .chars()
        .next()
        .filter(|ch| matches!(ch, ']' | '[' | '?'));
    let implicit_right = left_named
        && (tail.is_empty()
            || tail
                .trim_start()
                .starts_with([':', '+', '-', '*', '!', '#']));
    let (endpoint, tail) = if let Some(marker) = right_marker {
        (
            Endpoint::External(if marker == '[' {
                Side::Left
            } else {
                Side::Right
            }),
            tail[1..].trim_start(),
        )
    } else if implicit_right {
        (Endpoint::External(Side::Right), tail.trim_start())
    } else {
        message_endpoint(tail.trim_start())?
    };
    let right_named = !matches!(endpoint, Endpoint::External(_));
    if !left_named && !right_named {
        return Err((Syntax, "A sequence message requires a participant"));
    }
    if slope > 0 && (!left_named || !right_named) {
        return Err((Syntax, "An inclined message requires two named endpoints"));
    }
    if (!left_named || !right_named)
        && (matches!(parts.left, Endpoint::Aliased { .. })
            || matches!(endpoint, Endpoint::Aliased { .. }))
    {
        return Err((
            Syntax,
            "An external message requires a single participant name",
        ));
    }
    let two_crosses = left.mark == ArrowMark::Cross && right.mark == ArrowMark::Cross;
    let points_left = left.has_head && !right.has_head && !two_crosses;
    let (source, target) = if points_left {
        (&right, &left)
    } else {
        (&left, &right)
    };
    let head = if target.mark == ArrowMark::Open {
        ArrowHead::Open
    } else {
        ArrowHead::Filled
    };
    let part = if left.part == ArrowPart::Lower || right.part == ArrowPart::Lower {
        ArrowPart::Lower
    } else if left.part == ArrowPart::Upper || right.part == ArrowPart::Upper {
        ArrowPart::Upper
    } else {
        ArrowPart::Full
    };
    let arrow_details = ArrowDetails {
        source: source.mark,
        bidirectional: left.has_head && right.has_head,
        target: match target.mark {
            ArrowMark::Filled | ArrowMark::Open => None,
            ArrowMark::None if source.mark == ArrowMark::Cross => None,
            mark => Some(mark),
        },
        source_circle: source.circle,
        target_circle: target.circle,
        part,
        short: left_marker == Some('?') || right_marker == Some('?'),
        inclination: slope,
    };
    use ActivationKind::{Create, Destroy, End, Start};
    let (mut changes, tail) = [
        ("++--", &[Start, End][..]),
        ("--++", &[End, Start][..]),
        ("++", &[Start][..]),
        ("--", &[End][..]),
        ("**", &[Create][..]),
        ("!!", &[Destroy][..]),
    ]
    .into_iter()
    .find_map(|(token, changes)| {
        tail.strip_prefix(token)
            .map(|rest| (changes.to_vec(), rest.trim_start()))
    })
    .unwrap_or_else(|| (Vec::new(), tail));
    if !left_named || !right_named {
        changes.truncate(1);
    }
    let (life_color, tail) = color_prefix(tail);
    let label = if tail.is_empty() {
        None
    } else if let Some(label) = tail.strip_prefix(':') {
        Some(label.trim().replace("\\n", "\n"))
    } else {
        return Err((Unsupported, "Unsupported sequence message suffix"));
    };
    let arrow_start = start + before_arrow.len() - usize::from(left_marker.is_some());
    let arrow_end = start + before_arrow.len() + arrow_bytes + usize::from(right_marker.is_some());
    let arrow_span = expanded.text.span(arrow_start..arrow_end).unwrap();
    Ok(Message {
        left: parts.left,
        right: endpoint,
        arrow: expanded.text.slice(&arrow_span).unwrap().to_owned(),
        arrow_span,
        color,
        style,
        points_left,
        line: if dashes == 1 {
            LineStyle::Solid
        } else {
            LineStyle::Dashed
        },
        head,
        arrow_details,
        life_color,
        parallel_marker: parts
            .parallel
            .then(|| expanded.text.span(start..start + 1).unwrap()),
        changes,
        label,
    })
}
