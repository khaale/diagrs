use std::rc::Rc;

use diagrs_core::{AnnotationKind, NoteShape};

use super::{name_token, Failure, NodeKind, Syntax, Unsupported};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NoteBinding {
    #[default]
    Default,
    CompactSide,
    BareParticipant,
    BracedEntity,
    Member,
    Relationship,
    Floating,
    Alias(String),
}

/// Diagram-wide commands that do not introduce semantic entities.
pub enum Command {
    Annotation {
        kind: AnnotationKind,
        binding: NoteBinding,
        note_shape: NoteShape,
        placement: String,
        targets: Vec<String>,
        color: Option<String>,
        text: String,
    },
    Sprite {
        name: String,
        format: String,
        inline_data: Option<String>,
        multiline: bool,
    },
    TextLine(String),
    EndText,
    SkinParam {
        scope: String,
        name: String,
        value: String,
    },
    SkinStart(String),
    SkinEnd,
    Visibility {
        show: bool,
        selector: String,
        entity_only: bool,
    },
    Orientation {
        sideways: bool,
    },
    GroupStart {
        label: String,
        sequence: bool,
        color: Option<String>,
    },
    GroupEnd,
    Link {
        target: String,
    },
}

#[derive(Clone)]
struct TextBlock {
    ending: &'static str,
    sprite: bool,
    compact_side: bool,
}

#[derive(Clone, Default)]
pub(crate) struct Parser {
    text: Option<TextBlock>,
    skin: Option<Rc<str>>,
}

impl Parser {
    pub fn unfinished(&self) -> bool {
        self.text.is_some() || self.skin.is_some()
    }

    pub(crate) fn in_side_note(&self) -> bool {
        self.text
            .as_ref()
            .is_some_and(|text| text.ending == "end note" && !text.compact_side)
    }

    pub(crate) fn needs_legend_end(&self, line: &str) -> bool {
        let (keyword, tail) = split_annotation_keyword(line);
        !self.unfinished() && keyword.eq_ignore_ascii_case("legend") && legend_alignment(tail)
    }

    pub(crate) fn is_legend_end(line: &str) -> bool {
        line.eq_ignore_ascii_case("endlegend") || line.eq_ignore_ascii_case("end legend")
    }

    pub fn command(
        &mut self,
        line: &str,
        has_legend_end: bool,
    ) -> Option<Result<NodeKind, Failure>> {
        self.parse(line, has_legend_end)
            .map(|result| result.map(NodeKind::Shared))
    }

    fn parse(&mut self, line: &str, has_legend_end: bool) -> Option<Result<Command, Failure>> {
        use Command::*;
        if let Some(block) = &self.text {
            if block.ending == "</svg>" {
                if line.ends_with("</svg>") {
                    self.text = None;
                }
                return Some(Ok(TextLine(line.to_owned())));
            }
            let ends = if block.compact_side {
                line.eq_ignore_ascii_case("endnote") || line.eq_ignore_ascii_case("end note")
            } else {
                line.eq_ignore_ascii_case(block.ending)
                    || matches!(block.ending, "end note" | "end hnote" | "end rnote")
                        && note_end(line)
                    || block.sprite
                        && block.ending == "}"
                        && (line.eq_ignore_ascii_case("end sprite")
                            || line.eq_ignore_ascii_case("endsprite"))
                    || line
                        .get(..3)
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("end"))
                        && block.ending.get(3..).is_some_and(|expected| {
                            line[3..]
                                .trim_start()
                                .eq_ignore_ascii_case(expected.trim_start())
                        })
            };
            if ends {
                self.text = None;
                return Some(Ok(EndText));
            }
            return Some(Ok(TextLine(line.to_owned())));
        }
        if let Some(scope) = &self.skin {
            return Some(if line == "}" {
                self.skin = None;
                Ok(SkinEnd)
            } else {
                skin_property(scope, line)
            });
        }
        if together(line) {
            return Some(Ok(GroupStart {
                label: String::new(),
                sequence: false,
                color: None,
            }));
        }
        let (keyword, tail) = split_annotation_keyword(line);
        let floating = keyword.eq_ignore_ascii_case("floating");
        let (keyword, tail) = if floating {
            let (keyword, tail) = split_annotation_keyword(tail);
            if !keyword.eq_ignore_ascii_case("note") {
                return None;
            }
            (keyword, tail)
        } else {
            (keyword, tail)
        };
        let (keyword, tail, alignment) = if ["left", "center", "right"]
            .iter()
            .any(|value| keyword.eq_ignore_ascii_case(value))
        {
            let (next, remainder) = split_annotation_keyword(tail);
            if next.eq_ignore_ascii_case("header") || next.eq_ignore_ascii_case("footer") {
                (next, remainder, keyword)
            } else {
                (keyword, tail, "")
            }
        } else {
            (keyword, tail, "")
        };
        let lower = keyword.to_ascii_lowercase();
        let lower = lower.strip_suffix(':').unwrap_or(&lower);
        if super::arrow_token(tail).is_some() {
            return None;
        }
        if matches!(lower, "noteleft" | "noteright") && !keyword.ends_with(':') {
            let (remainder, color) = ending_color(tail);
            if !remainder.is_empty() {
                return None;
            }
            self.text = Some(TextBlock {
                ending: "end note",
                sprite: false,
                compact_side: true,
            });
            return Some(Ok(Annotation {
                kind: AnnotationKind::Note,
                binding: NoteBinding::CompactSide,
                note_shape: NoteShape::Default,
                placement: lower["note".len()..].to_owned(),
                targets: Vec::new(),
                color,
                text: String::new(),
            }));
        }
        let annotation = match lower {
            "title" => Some((AnnotationKind::Title, "end title")),
            "caption" => Some((AnnotationKind::Caption, "end caption")),
            "header" => Some((AnnotationKind::Header, "endheader")),
            "footer" => Some((AnnotationKind::Footer, "endfooter")),
            "legend" => Some((AnnotationKind::Legend, "endlegend")),
            "note" => Some((AnnotationKind::Note, "end note")),
            "hnote" => Some((AnnotationKind::Note, "end hnote")),
            "rnote" => Some((AnnotationKind::Note, "end rnote")),
            _ => None,
        };
        if let Some((kind, mut ending)) = annotation {
            let (binding, placement, targets, text, color, block) = if kind == AnnotationKind::Note
            {
                let braced = tail.strip_suffix('{').and_then(|head| {
                    let (binding, side, targets, text, color, block) =
                        note(head.trim_end(), floating).ok()?;
                    (block
                        && binding == NoteBinding::Default
                        && matches!(side.as_str(), "left" | "right" | "top" | "bottom"))
                    .then_some((NoteBinding::BracedEntity, side, targets, text, color, block))
                });
                if let Some(note) = braced {
                    ending = "}";
                    note
                } else {
                    match note(tail, floating) {
                        Ok(note) => note,
                        Err(failure) => return Some(Err(failure)),
                    }
                }
            } else if tail.is_empty()
                || kind == AnnotationKind::Legend && has_legend_end && legend_alignment(tail)
            {
                let placement = if kind == AnnotationKind::Legend {
                    tail
                } else {
                    alignment
                };
                (
                    NoteBinding::Default,
                    placement.to_owned(),
                    Vec::new(),
                    String::new(),
                    None,
                    true,
                )
            } else {
                (
                    NoteBinding::Default,
                    alignment.to_owned(),
                    Vec::new(),
                    band_text(tail).to_owned(),
                    None,
                    false,
                )
            };
            if block {
                self.text = Some(TextBlock {
                    ending,
                    sprite: false,
                    compact_side: false,
                });
            }
            let note_shape = match lower {
                "hnote" => NoteShape::Hexagon,
                "rnote" => NoteShape::Rectangle,
                _ => NoteShape::Default,
            };
            return Some(Ok(Annotation {
                kind,
                binding,
                note_shape,
                placement,
                targets,
                color,
                text,
            }));
        }
        Some(match lower {
            "skinparam" => {
                if let Some(scope) = tail.strip_suffix('{') {
                    let scope = scope.trim_end();
                    if scope.is_empty() {
                        return Some(Err((Syntax, "Expected skin parameter scope")));
                    }
                    self.skin = Some(Rc::from(scope));
                    Ok(SkinStart(scope.to_owned()))
                } else {
                    skin_property("", tail)
                }
            }
            "hide" | "show" | "hide-class" | "show-class" if !tail.is_empty() => Ok(Visibility {
                show: lower.starts_with("show"),
                selector: tail.to_owned(),
                entity_only: lower.ends_with("-class"),
            }),
            "left" if tail.eq_ignore_ascii_case("to right direction") => {
                Ok(Orientation { sideways: true })
            }
            "top" if tail.eq_ignore_ascii_case("to bottom direction") => {
                Ok(Orientation { sideways: false })
            }
            "box" => sequence_box(tail),
            "end" if tail.eq_ignore_ascii_case("box") => Ok(GroupEnd),
            "endbox" if tail.is_empty() => Ok(GroupEnd),
            "sprite" => self.sprite(tail),
            "url" if tail.starts_with("of ") => {
                let (name, value) = match name_token(tail[3..].trim_start()) {
                    Ok(parts) => parts,
                    Err(()) => return Some(Err((Syntax, "Expected hyperlink owner"))),
                };
                if value
                    .strip_prefix("is ")
                    .is_some_and(|link| link.starts_with("[[") && link.ends_with("]]"))
                {
                    Ok(Link {
                        target: name.to_owned(),
                    })
                } else {
                    Err((Unsupported, "Unsupported hyperlink directive"))
                }
            }
            _ => return None,
        })
    }

    fn sprite(&mut self, tail: &str) -> Result<Command, Failure> {
        let (name, tail) = tail
            .split_once(char::is_whitespace)
            .ok_or((Syntax, "Expected a sprite name and payload"))?;
        let name = name.trim_start_matches('$');
        if !crate::sprites::valid_name(name) {
            return Err((Syntax, "Invalid sprite name"));
        }
        let tail = tail.trim_start();
        let (format, payload) = if tail.starts_with("<svg") {
            ("svg", tail)
        } else if let Some(tail) = tail.strip_prefix('[') {
            let (format, payload) = tail
                .split_once(']')
                .ok_or((Syntax, "Unclosed sprite format"))?;
            if format == crate::sprites::FILE_FORMAT {
                return Err((Unsupported, "Unsupported inline sprite format"));
            }
            (format, payload)
        } else if tail == "{" {
            ("", tail)
        } else if !tail.is_empty() && !tail.contains(['{', '}', '<', '>', '"', '#']) {
            (crate::sprites::FILE_FORMAT, tail)
        } else {
            return Err((Unsupported, "Unsupported sprite payload or file target"));
        };
        let payload = payload.trim();
        let ending = if payload == "{" {
            Some("}")
        } else if format == "svg" && !crate::sprites::closes_svg(payload) {
            Some("</svg>")
        } else {
            None
        };
        let inline_data = if payload == "{" {
            None
        } else if (format.ends_with('z')
            || format.ends_with("/color")
            || matches!(format, "svg" | crate::sprites::FILE_FORMAT))
            && !payload.is_empty()
        {
            Some(payload.to_owned())
        } else {
            return Err((Unsupported, "Expected a sprite block or compressed payload"));
        };
        self.text = ending.map(|ending| TextBlock {
            ending,
            sprite: true,
            compact_side: false,
        });
        Ok(Command::Sprite {
            name: name.to_owned(),
            format: format.to_owned(),
            inline_data,
            multiline: ending.is_some(),
        })
    }
}

fn skin_property(scope: &str, line: &str) -> Result<Command, Failure> {
    let (name, value) = line
        .split_once(char::is_whitespace)
        .ok_or((Syntax, "Expected a skin parameter and value"))?;
    Ok(Command::SkinParam {
        scope: scope.to_owned(),
        name: name.to_owned(),
        value: value.trim_start().to_owned(),
    })
}

fn ending_color(input: &str) -> (&str, Option<String>) {
    let (head, token) = input
        .rsplit_once(char::is_whitespace)
        .unwrap_or(("", input));
    if token
        .strip_prefix('#')
        .is_some_and(|s| !s.is_empty() && s.bytes().all(|byte| byte.is_ascii_alphanumeric()))
    {
        (head.trim_end(), Some(token.to_owned()))
    } else {
        (input, None)
    }
}

fn sequence_box(tail: &str) -> Result<Command, Failure> {
    let (title, color) = if tail.starts_with('"') {
        let (title, suffix) = name_token(tail).map_err(|_| (Syntax, "Invalid box title"))?;
        let (remaining, color) = ending_color(suffix);
        if !remaining.is_empty() {
            return Err((Unsupported, "Unsupported sequence box suffix"));
        }
        (title, color)
    } else {
        ending_color(tail)
    };
    Ok(Command::GroupStart {
        label: title.to_owned(),
        sequence: true,
        color,
    })
}

type Note = (
    NoteBinding,
    String,
    Vec<String>,
    String,
    Option<String>,
    bool,
);

fn note(tail: &str, floating: bool) -> Result<Note, Failure> {
    let mut quoted = false;
    let mut escaped = false;
    let colon = tail.char_indices().find_map(|(index, ch)| {
        if ch == '"' && !escaped {
            quoted = !quoted;
        }
        escaped = ch == '\\' && !escaped;
        (ch == ':'
            && !quoted
            && !tail[..index].ends_with(':')
            && !tail[index + 1..].starts_with(':'))
        .then_some(index)
    });
    let (head, text) = colon.map_or((tail, None), |index| {
        (
            tail[..index].trim_end(),
            Some(tail[index + 1..].trim_start().to_owned()),
        )
    });
    let (head, color) = ending_color(head);
    if text.is_none() && head.starts_with('"') {
        if let Ok((text, suffix)) = name_token(head) {
            let (keyword, alias) = split_keyword(suffix);
            if keyword.eq_ignore_ascii_case("as") {
                if let Ok((alias, "")) = name_token(alias) {
                    return Ok((
                        NoteBinding::Alias(alias.to_owned()),
                        String::new(),
                        Vec::new(),
                        text.to_owned(),
                        color,
                        false,
                    ));
                }
            }
        }
    }

    let (side, tail) = split_keyword(head);
    let mut placement = side.to_ascii_lowercase();
    let mut binding = if floating {
        NoteBinding::Floating
    } else {
        NoteBinding::Default
    };
    let (link_keyword, link_target) =
        if matches!(placement.as_str(), "left" | "right" | "top" | "bottom") {
            split_keyword(tail)
        } else {
            (side, tail)
        };
    let references = if link_target.eq_ignore_ascii_case("link")
        && (link_keyword.eq_ignore_ascii_case("on") || placement == "of")
    {
        binding = NoteBinding::Relationship;
        if matches!(placement.as_str(), "on" | "of") {
            placement = "bottom".to_owned();
        }
        ""
    } else {
        match placement.as_str() {
            "left" | "right" | "top" | "bottom" => {
                let (keyword, rest) = split_keyword(tail);
                if keyword.eq_ignore_ascii_case("of") {
                    if rest.is_empty() {
                        return Err((Syntax, "Expected note target"));
                    }
                    rest
                } else if tail.is_empty() {
                    ""
                } else if matches!(placement.as_str(), "left" | "right") {
                    binding = NoteBinding::BareParticipant;
                    tail
                } else {
                    return Err((Unsupported, "Unsupported note target or placement"));
                }
            }
            "over" if !tail.is_empty() => tail,
            "across" | "" if tail.is_empty() => "",
            "as" if name_token(tail).is_ok_and(|(_, rest)| rest.is_empty()) => {
                binding = NoteBinding::Alias(name_token(tail).unwrap().0.to_owned());
                placement.clear();
                ""
            }
            _ => return Err((Unsupported, "Unsupported note target or placement")),
        }
    };
    if text.is_none() && matches!(placement.as_str(), "left" | "right") {
        if let Some((owner, member)) = references.split_once("::") {
            if let (Ok((owner, "")), Ok((member, ""))) = (name_token(owner), name_token(member)) {
                return Ok((
                    NoteBinding::Member,
                    placement,
                    vec![format!("{owner}::{member}")],
                    String::new(),
                    color,
                    true,
                ));
            }
        }
    }
    let mut targets = Vec::new();
    let mut remaining = references;
    while !remaining.is_empty() {
        let (name, trailing) =
            name_token(remaining).map_err(|_| (Syntax, "Invalid note target"))?;
        targets.push(name.to_owned());
        if trailing.is_empty() {
            break;
        }
        remaining = trailing
            .strip_prefix(',')
            .map(str::trim_start)
            .filter(|tail| !tail.is_empty())
            .ok_or((Unsupported, "Unsupported note suffix"))?;
    }
    let block = text.is_none();
    Ok((
        binding,
        placement,
        targets,
        text.unwrap_or_default(),
        color,
        block,
    ))
}

pub(crate) fn colored_side_note_header(line: &str) -> bool {
    let mut words = line.split_whitespace();
    matches!(
        (words.next(), words.next(), words.next(), words.next()),
        (Some(keyword), Some(side), Some(color), None)
            if keyword.eq_ignore_ascii_case("note")
                && ["left", "right"].iter().any(|side_word| side.eq_ignore_ascii_case(side_word))
                && ending_color(color).1.is_some()
    )
}

pub(crate) fn note_end(line: &str) -> bool {
    let Some((prefix, rest)) = line.split_at_checked(3) else {
        return false;
    };
    prefix.eq_ignore_ascii_case("end")
        && ["note", "hnote", "rnote"]
            .iter()
            .any(|ending| rest.trim_start().eq_ignore_ascii_case(ending))
}

fn band_text(tail: &str) -> &str {
    let text = tail.strip_prefix(':').unwrap_or(tail).trim_start();
    text.strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'))
        .unwrap_or(text)
}

fn legend_alignment(tail: &str) -> bool {
    let (first, rest) = split_keyword(tail);
    let aligned = |word: &str| {
        ["left", "right", "center"]
            .iter()
            .any(|side| word.eq_ignore_ascii_case(side))
    };
    if first.eq_ignore_ascii_case("top") || first.eq_ignore_ascii_case("bottom") {
        rest.is_empty() || aligned(rest)
    } else {
        rest.is_empty() && aligned(first)
    }
}

fn split_annotation_keyword(line: &str) -> (&str, &str) {
    let (word, tail) = split_keyword(line);
    if let Some((keyword, _)) = word.split_once(':') {
        if [
            "note", "hnote", "rnote", "title", "caption", "legend", "header", "footer",
        ]
        .iter()
        .any(|candidate| keyword.eq_ignore_ascii_case(candidate))
        {
            return (keyword, &line[keyword.len()..]);
        }
    }
    (word, tail)
}

fn split_keyword(line: &str) -> (&str, &str) {
    let (keyword, tail) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    (keyword, tail.trim_start())
}

pub(crate) fn together(line: &str) -> bool {
    line.strip_suffix('{')
        .is_some_and(|word| word.trim_end().eq_ignore_ascii_case("together"))
}
