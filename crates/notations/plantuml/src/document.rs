use diagrs_core::{Diagnostic, DiagnosticKind, SourceFile, SourceSpan};

pub(crate) fn uml_header(text: &str) -> Option<&str> {
    let header = text.strip_prefix("@startuml")?;
    (header.is_empty() || header.starts_with(|ch: char| ch == '(' || ch.is_whitespace()))
        .then_some(header.trim_start())
}

/// Independently inspectable authored input and its PlantUML block boundaries.
pub struct Document {
    pub(crate) source: SourceFile,
    pub(crate) blocks: Vec<AuthoredBlock>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    comments: Vec<SourceSpan>,
}

pub struct AuthoredBlock {
    pub span: SourceSpan,
    pub body: SourceSpan,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) creole: bool,
}

impl AuthoredBlock {
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

impl Document {
    /// Authored comment fragments in source order, including block delimiters.
    pub fn comments(&self) -> &[SourceSpan] {
        &self.comments
    }

    pub fn source(&self) -> &SourceFile {
        &self.source
    }

    pub fn blocks(&self) -> &[AuthoredBlock] {
        &self.blocks
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn scan(source: &SourceFile) -> Self {
        let mut document = Self {
            source: source.clone(),
            blocks: Vec::new(),
            diagnostics: Vec::new(),
            comments: Vec::new(),
        };
        let mut start = None;
        let mut in_comment = false;
        let mut next = 0;
        for raw in source.text().split_inclusive('\n') {
            let start_offset = next;
            next += raw.len();
            let command = command_range(raw, &mut in_comment, |range| {
                document.comments.push(
                    source
                        .span(start_offset + range.start..start_offset + range.end)
                        .unwrap(),
                );
            });
            let Some(range) = command else { continue };
            let span = source
                .span(start_offset + range.start..start_offset + range.end)
                .unwrap();
            let text = &raw[range];
            let marker = if uml_header(text).is_some() {
                Some("@startuml")
            } else {
                text.split_whitespace().next()
            };
            match marker {
                Some(tag @ ("@startuml" | "@startcreole")) => {
                    if let Some((opening, body, creole)) = start {
                        document.push_unclosed(opening, body, span.bytes().start, creole);
                    }
                    start = Some((span.bytes().start, next, tag == "@startcreole"));
                }
                Some(tag @ ("@enduml" | "@endcreole")) => {
                    if let Some((opening, body, creole)) =
                        start.filter(|(_, _, creole)| *creole == (tag == "@endcreole"))
                    {
                        start = None;
                        document.blocks.push(AuthoredBlock {
                            span: source.span(opening..span.bytes().end).unwrap(),
                            body: source.span(body..span.bytes().start).unwrap(),
                            diagnostics: Vec::new(),
                            creole,
                        });
                    } else {
                        document.diagnostics.push(Diagnostic::located(
                            DiagnosticKind::Syntax,
                            format!("Unexpected {tag}"),
                            span,
                        ));
                    }
                }
                _ => {}
            }
        }
        if let Some((opening, body, creole)) = start {
            document.push_unclosed(opening, body, source.text().len(), creole);
        }
        document
    }

    fn push_unclosed(&mut self, opening: usize, body: usize, end: usize, creole: bool) {
        let span = self.source.span(opening..end).unwrap();
        self.blocks.push(AuthoredBlock {
            span: span.clone(),
            body: self.source.span(body..end).unwrap(),
            diagnostics: vec![Diagnostic::located(
                DiagnosticKind::Syntax,
                if creole {
                    "Missing @endcreole"
                } else {
                    "Missing @enduml"
                },
                span,
            )],
            creole,
        });
    }
}

/// Yields trimmed commands with their authored byte ranges and the next line's offset.
pub(crate) fn lines(
    source: &SourceFile,
    span: SourceSpan,
) -> impl Iterator<Item = (&str, SourceSpan, usize)> {
    let mut offset = span.bytes().start;
    let mut in_comment = false;
    source
        .slice(&span)
        .unwrap()
        .split_inclusive('\n')
        .filter_map(move |raw| {
            let start = offset;
            offset += raw.len();
            let range = command_range(raw, &mut in_comment, |_| {})?;
            let span = source.span(start + range.start..start + range.end).unwrap();
            Some((&raw[range], span, offset))
        })
}

fn command_range(
    raw: &str,
    in_comment: &mut bool,
    mut comment: impl FnMut(std::ops::Range<usize>),
) -> Option<std::ops::Range<usize>> {
    let line = raw.trim_end();
    let mut start = line.len() - line.trim_start().len();
    let mut end = line.len();
    let mut has_command = false;
    let mut quote = None;
    let mut tim = line[start..].starts_with('!');
    let mut cursor = if *in_comment { 0 } else { start };
    while cursor < line.len() {
        let tail = &line[cursor..];
        if *in_comment {
            let close = tail.find("'/").map(|offset| cursor + offset + 2);
            let stop = close.unwrap_or(line.len());
            comment(cursor..stop);
            *in_comment = close.is_none();
            cursor = stop;
            if !has_command {
                start = cursor + line[cursor..].len() - line[cursor..].trim_start().len();
                cursor = start;
                tim = line[start..].starts_with('!');
            }
        } else if quote.is_none() && tail.starts_with("/'") {
            if has_command {
                end = end.min(cursor);
            }
            *in_comment = true;
            if let Some(close) = tail[2..].find("'/") {
                let stop = cursor + close + 4;
                comment(cursor..stop);
                cursor = stop;
                *in_comment = false;
                if !has_command {
                    start = cursor + line[cursor..].len() - line[cursor..].trim_start().len();
                    cursor = start;
                    tim = line[start..].starts_with('!');
                }
            } else {
                comment(cursor..line.len());
                break;
            }
        } else if !has_command && tail.starts_with('\'') {
            comment(cursor..line.len());
            return None;
        } else if quote.is_some() && tail.starts_with('\\') {
            cursor += tail.chars().take(2).map(char::len_utf8).sum::<usize>();
        } else {
            let ch = tail.chars().next().unwrap();
            if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() && (ch == '"' || (tim && ch == '\'')) {
                quote = Some(ch);
            }
            has_command |= !ch.is_whitespace();
            cursor += ch.len_utf8();
        }
    }
    (has_command && start < end).then(|| start..start + line[start..end].trim_end().len())
}
