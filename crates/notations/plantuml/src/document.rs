use diagrs_core::{Diagnostic, DiagnosticKind, SourceFile, SourceSpan};

/// Independently inspectable authored input and its PlantUML block boundaries.
pub struct Document {
    pub(crate) source: SourceFile,
    pub(crate) blocks: Vec<AuthoredBlock>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

pub struct AuthoredBlock {
    pub span: SourceSpan,
    pub body: SourceSpan,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl Document {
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
        };
        let mut start = None;
        for (line, span, next) in lines(source, source.full_span()) {
            match line.split_whitespace().next() {
                Some("@startuml") => {
                    if let Some((opening, body)) = start {
                        document.push_unclosed(opening, body, span.bytes().start);
                    }
                    start = Some((span.bytes().start, next));
                }
                Some("@enduml") => {
                    if let Some((opening, body)) = start.take() {
                        document.blocks.push(AuthoredBlock {
                            span: source.span(opening..span.bytes().end).unwrap(),
                            body: source.span(body..span.bytes().start).unwrap(),
                            diagnostics: Vec::new(),
                        });
                    } else {
                        document.diagnostics.push(Diagnostic::located(
                            DiagnosticKind::Syntax,
                            "Unexpected @enduml",
                            span,
                        ));
                    }
                }
                _ => {}
            }
        }
        if let Some((opening, body)) = start {
            document.push_unclosed(opening, body, source.text().len());
        }
        document
    }

    fn push_unclosed(&mut self, opening: usize, body: usize, end: usize) {
        let span = self.source.span(opening..end).unwrap();
        self.blocks.push(AuthoredBlock {
            span: span.clone(),
            body: self.source.span(body..end).unwrap(),
            diagnostics: vec![Diagnostic::located(
                DiagnosticKind::Syntax,
                "Missing @enduml",
                span,
            )],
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
            let range = command_range(raw, &mut in_comment)?;
            let span = source.span(start + range.start..start + range.end).unwrap();
            Some((&raw[range], span, offset))
        })
}

fn command_range(raw: &str, in_comment: &mut bool) -> Option<std::ops::Range<usize>> {
    let line = raw.trim();
    if *in_comment {
        *in_comment = !line.ends_with("'/");
        return None;
    }
    let mut start = raw.len() - raw.trim_start().len();
    let command = if let Some(comment) = line.strip_prefix("/'") {
        let Some((_, rest)) = comment.split_once("'/") else {
            *in_comment = true;
            return None;
        };
        let command = rest.trim_start();
        start += line.len() - command.len();
        command
    } else if line.ends_with("'/") {
        line.rsplit_once("/'")
            .map_or(line, |(command, _)| command.trim_end())
    } else {
        line
    };
    (!command.is_empty() && !command.starts_with('\'')).then_some(start..start + command.len())
}
