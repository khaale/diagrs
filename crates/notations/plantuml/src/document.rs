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

/// Dialect established by the authored block delimiters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dialect {
    Uml,
    Creole,
    Files,
    Json,
}

impl Dialect {
    pub fn from_opening(marker: &str) -> Option<Self> {
        match marker {
            "@startuml" => Some(Self::Uml),
            "@startcreole" => Some(Self::Creole),
            "@startfiles" => Some(Self::Files),
            "@startjson" => Some(Self::Json),
            _ => None,
        }
    }

    pub fn closing(self) -> &'static str {
        match self {
            Self::Uml => "@enduml",
            Self::Creole => "@endcreole",
            Self::Files => "@endfiles",
            Self::Json => "@endjson",
        }
    }

    pub(crate) fn is_data(self) -> bool {
        matches!(self, Self::Files | Self::Json)
    }
}

pub struct AuthoredBlock {
    pub span: SourceSpan,
    pub body: SourceSpan,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub dialect: Dialect,
}

impl AuthoredBlock {
    pub fn is_closed(&self) -> bool {
        self.body.bytes().end != self.span.bytes().end
    }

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
        let mut start: Option<(usize, usize, Dialect)> = None;
        let mut in_comment = false;
        let mut next = 0;
        for raw in source.text().split_inclusive('\n') {
            let start_offset = next;
            next += raw.len();
            let command = if start.is_some_and(|(_, _, dialect)| dialect.is_data()) {
                // A data block owns its bytes. In particular, comment markers in
                // path names or malformed JSON cannot hide later block delimiters.
                let trimmed = raw.trim();
                let leading = raw.len() - raw.trim_start().len();
                (!trimmed.is_empty()).then_some(leading..leading + trimmed.len())
            } else {
                command_range(raw, &mut in_comment, |range| {
                    document.comments.push(
                        source
                            .span(start_offset + range.start..start_offset + range.end)
                            .unwrap(),
                    );
                })
            };
            let Some(range) = command else { continue };
            let Some(tag) = raw[range.clone()].split_whitespace().next() else {
                continue;
            };
            let span = source
                .span(start_offset + range.start..start_offset + range.end)
                .unwrap();
            let opening_tag = if uml_header(&raw[range]).is_some() {
                "@startuml"
            } else {
                tag
            };
            if let Some(dialect) = Dialect::from_opening(opening_tag) {
                if let Some((opening, body, previous)) = start {
                    document.push_unclosed(opening, body, span.bytes().start, previous);
                }
                if dialect.is_data() {
                    in_comment = false;
                }
                start = Some((span.bytes().start, next, dialect));
            } else if let Some((opening, body, dialect)) =
                start.filter(|(_, _, dialect)| dialect.closing() == tag)
            {
                start = None;
                document.blocks.push(AuthoredBlock {
                    span: source.span(opening..span.bytes().end).unwrap(),
                    body: source.span(body..span.bytes().start).unwrap(),
                    diagnostics: Vec::new(),
                    dialect,
                });
            } else if !start.is_some_and(|(_, _, dialect)| dialect.is_data())
                && matches!(tag, "@enduml" | "@endcreole" | "@endfiles" | "@endjson")
            {
                document.diagnostics.push(Diagnostic::located(
                    DiagnosticKind::Syntax,
                    format!("Unexpected {tag}"),
                    span,
                ));
            }
        }
        if let Some((opening, body, dialect)) = start {
            document.push_unclosed(opening, body, source.text().len(), dialect);
        }
        document
    }

    fn push_unclosed(&mut self, opening: usize, body: usize, end: usize, dialect: Dialect) {
        let span = self.source.span(opening..end).unwrap();
        self.blocks.push(AuthoredBlock {
            span: span.clone(),
            body: self.source.span(body..end).unwrap(),
            diagnostics: vec![Diagnostic::located(
                DiagnosticKind::Syntax,
                format!("Missing {}", dialect.closing()),
                span,
            )],
            dialect,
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
