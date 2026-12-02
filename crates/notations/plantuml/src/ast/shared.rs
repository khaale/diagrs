use diagrs_core::AnnotationKind;

use super::{name_token, Failure, NodeKind, Syntax, Unsupported};

/// Diagram-wide commands that do not introduce semantic entities.
pub enum Command {
    Annotation {
        kind: AnnotationKind,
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

struct TextBlock {
    ending: &'static str,
}

#[derive(Default)]
pub(crate) struct Parser {
    text: Option<TextBlock>,
    skin: Option<String>,
}

impl Parser {
    pub fn unfinished(&self) -> bool {
        self.text.is_some() || self.skin.is_some()
    }

    pub fn command(&mut self, line: &str) -> Option<Result<NodeKind, Failure>> {
        self.parse(line).map(|result| result.map(NodeKind::Shared))
    }

    fn parse(&mut self, line: &str) -> Option<Result<Command, Failure>> {
        use Command::*;
        if let Some(block) = &self.text {
            if block.ending == "</svg>" {
                if line.ends_with("</svg>") {
                    self.text = None;
                }
                return Some(Ok(TextLine(line.to_owned())));
            }
            return Some(Ok(
                if line.eq_ignore_ascii_case(block.ending)
                    || block.ending == "}"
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
                {
                    self.text = None;
                    EndText
                } else {
                    TextLine(line.to_owned())
                },
            ));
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
        let (keyword, tail) = split_keyword(line);
        let (keyword, tail, alignment) = if ["left", "center", "right"]
            .iter()
            .any(|value| keyword.eq_ignore_ascii_case(value))
        {
            let (next, remainder) = split_keyword(tail);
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
        if let Some((kind, ending)) = annotation {
            let (placement, targets, text, color, block) = if kind == AnnotationKind::Note {
                match note(tail) {
                    Ok(note) => note,
                    Err(failure) => return Some(Err(failure)),
                }
            } else if kind == AnnotationKind::Legend || tail.is_empty() {
                let placement = if kind == AnnotationKind::Legend {
                    tail
                } else {
                    alignment
                };
                (placement.to_owned(), Vec::new(), String::new(), None, true)
            } else {
                (
                    alignment.to_owned(),
                    Vec::new(),
                    tail.strip_prefix(':')
                        .unwrap_or(tail)
                        .trim_start()
                        .to_owned(),
                    None,
                    false,
                )
            };
            if block {
                self.text = Some(TextBlock { ending });
            }
            return Some(Ok(Annotation {
                kind,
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
                    self.skin = Some(scope.to_owned());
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
        self.text = ending.map(|ending| TextBlock { ending });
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

type Note = (String, Vec<String>, String, Option<String>, bool);

fn note(tail: &str) -> Result<Note, Failure> {
    let (head, text) = tail.split_once(':').map_or((tail, None), |(head, text)| {
        (head.trim_end(), Some(text.trim_start().to_owned()))
    });
    let (head, color) = ending_color(head);
    let mut targets = Vec::new();
    let (placement, references) = if let Some((side, names)) = head.split_once(" of ") {
        (side, names)
    } else if let Some(names) = head.strip_prefix("over ") {
        ("over", names)
    } else if head
        .strip_prefix("as ")
        .is_some_and(|alias| name_token(alias).is_ok_and(|(_, tail)| tail.is_empty()))
    {
        ("", "")
    } else if matches!(head, "left" | "right" | "top" | "bottom" | "") {
        (head, "")
    } else {
        return Err((Unsupported, "Unsupported note target or placement"));
    };
    for name in references.split(',').filter(|name| !name.trim().is_empty()) {
        let (name, trailing) =
            name_token(name.trim()).map_err(|_| (Syntax, "Invalid note target"))?;
        if !trailing.is_empty() {
            return Err((Unsupported, "Unsupported note suffix"));
        }
        targets.push(name.to_owned());
    }
    let block = text.is_none();
    Ok((
        placement.to_owned(),
        targets,
        text.unwrap_or_default(),
        color,
        block,
    ))
}

fn split_keyword(line: &str) -> (&str, &str) {
    let (keyword, tail) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    (keyword, tail.trim_start())
}

pub(crate) fn together(line: &str) -> bool {
    line.strip_suffix('{')
        .is_some_and(|word| word.trim_end().eq_ignore_ascii_case("together"))
}
