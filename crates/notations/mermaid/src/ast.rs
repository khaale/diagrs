//! Authored Mermaid commands and their UTF-8 byte ranges.

use diagrs_core::{Block, Diagnostic, DiagnosticKind, SourceFile, SourceSpan};

#[derive(Clone, Debug)]
pub struct Ast {
    pub source: SourceSpan,
    pub header: SourceSpan,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub span: SourceSpan,
    pub command: Command,
}

#[derive(Clone, Debug)]
pub enum Command {
    Participant {
        id: Token,
        label: Option<Token>,
    },
    Message {
        from: Token,
        arrow: Token,
        to: Token,
        label: Token,
    },
    Alt(Option<Token>),
    Else(Option<Token>),
    End,
    Recovery(Diagnostic),
}

#[derive(Clone, Debug)]
pub struct Token {
    pub text: String,
    pub span: SourceSpan,
}

impl Ast {
    /// Parses one standalone sequence diagram, retaining unsupported commands for recovery.
    pub fn parse(source: &SourceFile) -> Result<Self, Diagnostic> {
        let mut offset = 0;
        let mut lines = source.text().split_inclusive('\n').filter_map(|raw| {
            let line = Line {
                source,
                offset: offset + raw.len() - raw.trim_start().len(),
                text: raw.trim(),
            };
            offset += raw.len();
            (!line.text.is_empty()
                && (!line.text.starts_with("%%") || line.text.starts_with("%%{")))
            .then_some(line)
        });
        let Some(header) = lines
            .next()
            .filter(|line| line.text.eq_ignore_ascii_case("sequenceDiagram"))
        else {
            return Err(Diagnostic::located(
                DiagnosticKind::Unrecognized,
                "Expected a standalone Mermaid sequenceDiagram",
                source.full_span(),
            ));
        };
        let mut nodes = Vec::new();
        // Keep unsupported groups opaque so their messages and separators
        // cannot become events in a surrounding supported alternative.
        let mut skipped_depth = 0;
        for line in lines {
            let text = line.text;
            let keyword = text.split_whitespace().next().unwrap().to_ascii_lowercase();
            let unsupported_group = matches!(
                keyword.as_str(),
                "loop" | "opt" | "par" | "par_over" | "critical" | "break" | "rect" | "box"
            );
            if skipped_depth > 0 {
                if unsupported_group || keyword == "alt" {
                    skipped_depth += 1;
                } else if text.eq_ignore_ascii_case("end") {
                    skipped_depth -= 1;
                }
                continue;
            }

            let span = line.span(0, text.len());
            let command = if unsupported_group {
                skipped_depth = 1;
                None
            } else {
                line.command(&keyword)
            }
            .unwrap_or_else(|| {
                Command::Recovery(Diagnostic::located(
                    DiagnosticKind::Unsupported,
                    "Unsupported Mermaid sequence statement",
                    span.clone(),
                ))
            });
            nodes.push(Node { span, command });
        }
        Ok(Self {
            source: source.full_span(),
            header: header.span(0, header.text.len()),
            nodes,
        })
    }

    pub fn analyze(&self) -> Block {
        crate::lower::lower(self)
    }
}

struct Line<'a> {
    source: &'a SourceFile,
    offset: usize,
    text: &'a str,
}

impl Line<'_> {
    fn command(&self, keyword: &str) -> Option<Command> {
        let tail = keyword.len();
        match keyword {
            "alt" => Some(Command::Alt(self.label(tail))),
            "else" => Some(Command::Else(self.label(tail))),
            _ if self.text.contains(';') => None,
            "participant" => self.participant(tail),
            "end" if self.text.eq_ignore_ascii_case("end") => Some(Command::End),
            _ => self.message(),
        }
    }

    fn participant(&self, tail: usize) -> Option<Command> {
        let declaration = self.text[tail..].trim_start();
        let start = self.text.len() - declaration.len();
        let id = declaration.split_whitespace().next()?;
        if !identifier(id) {
            return None;
        }
        let rest = declaration[id.len()..].trim();
        let label = if rest.is_empty() {
            None
        } else {
            let keyword = rest.split_whitespace().next()?;
            if !keyword.eq_ignore_ascii_case("as") {
                return None;
            }
            let alias_start = self.text.len() - rest.len() + keyword.len();
            Some(self.label(alias_start)?)
        };
        Some(Command::Participant {
            id: self.token(start, start + id.len()),
            label,
        })
    }

    fn message(&self) -> Option<Command> {
        let (route, _) = self.text.split_once(':')?;
        let arrow_start = route.find('-')?;
        let arrow = ["-->>", "->>"]
            .into_iter()
            .find(|arrow| route[arrow_start..].starts_with(arrow))?;
        let arrow_end = arrow_start + arrow.len();
        let colon = route.len();
        if !identifier(route[..arrow_start].trim()) || !identifier(route[arrow_end..].trim()) {
            return None;
        }
        Some(Command::Message {
            from: self.token(0, arrow_start),
            arrow: self.token(arrow_start, arrow_end),
            to: self.token(arrow_end, colon),
            label: self.label(colon + 1)?,
        })
    }

    fn label(&self, start: usize) -> Option<Token> {
        (!self.text[start..].trim().is_empty()).then(|| self.token(start, self.text.len()))
    }

    fn token(&self, start: usize, end: usize) -> Token {
        let span = self.span(start, end);
        Token {
            text: self.source.slice(&span).unwrap().to_owned(),
            span,
        }
    }

    fn span(&self, start: usize, end: usize) -> SourceSpan {
        let raw = &self.text[start..end];
        let trimmed_start = start + raw.len() - raw.trim_start().len();
        let trimmed_end = trimmed_start + raw.trim().len();
        self.source
            .span(self.offset + trimmed_start..self.offset + trimmed_end)
            .unwrap()
    }
}

fn identifier(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
}
