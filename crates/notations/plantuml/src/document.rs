use std::{
    borrow::Cow,
    ops::{Deref, Range},
};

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
    Yaml,
}

impl Dialect {
    pub fn from_opening(marker: &str) -> Option<Self> {
        match marker {
            "@startuml" => Some(Self::Uml),
            "@startcreole" => Some(Self::Creole),
            "@startfiles" => Some(Self::Files),
            "@startjson" => Some(Self::Json),
            "@startyaml" => Some(Self::Yaml),
            _ => None,
        }
    }

    pub fn closing(self) -> &'static str {
        match self {
            Self::Uml => "@enduml",
            Self::Creole => "@endcreole",
            Self::Files => "@endfiles",
            Self::Json => "@endjson",
            Self::Yaml => "@endyaml",
        }
    }

    pub(crate) fn is_data(self) -> bool {
        matches!(self, Self::Files | Self::Json | Self::Yaml)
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
        Self::scan_input(source, false)
    }

    /// Scan a partial input stream before EOF. An indented frame marker may
    /// still belong to a YAML quoted scalar that continues in the next chunk.
    pub fn scan_prefix(source: &SourceFile) -> Self {
        Self::scan_input(source, true)
    }

    fn scan_input(source: &SourceFile, incomplete_input: bool) -> Self {
        let mut document = Self {
            source: source.clone(),
            blocks: Vec::new(),
            diagnostics: Vec::new(),
            comments: Vec::new(),
        };
        let mut start: Option<(usize, usize, Dialect)> = None;
        let mut scanner = CommentScanner::default();
        let mut next = 0;
        let mut input = source.text().split_inclusive('\n').peekable();
        let mut comment_open = None;
        let mut commented_end = None;
        let mut yaml_frames: Option<crate::data::LiteralFrames<'_>> = None;
        while let Some(raw) = input.next() {
            let start_offset = next;
            let raw_opening = physical_opening(raw);
            let (_, raw_tag) = frame_tags(raw);
            let at_frame = raw_opening.is_some()
                || start.is_some_and(|(_, _, dialect)| {
                    let closing = dialect.closing();
                    raw_tag == closing
                        || scanner.in_comment
                            && raw_tag.starts_with("@end")
                            && CommentScanner::default()
                                .scan(raw, |_| {})
                                .is_some_and(|line| frame_tags(&line).1 == closing)
                });
            let frame_column =
                at_frame.then(|| raw.len() - raw.trim_start_matches([' ', '\t']).len());
            if yaml_frames
                .as_mut()
                .is_some_and(|frames| frames.advance(frame_column, incomplete_input))
            {
                next += raw.len();
                continue;
            }
            // Physical frame markers recover an interrupted diagram. An opaque
            // preamble still owns its comments until their closing delimiter.
            let interrupted = start.is_some() && at_frame && scanner.in_comment;
            let comment_diagnostic = interrupted.then(|| {
                scanner = CommentScanner::default();
                unterminated_comment(comment_open.take().expect("multiline comment opener"))
            });

            let in_data = start.is_some_and(|(_, _, dialect)| dialect.is_data());
            let command = if in_data {
                // Standalone data owns its bytes, including comment markers
                // and backslashes. Their parsers receive the raw body.
                next += raw.len();
                borrowed_line(raw, 0..raw.len(), true)
            } else {
                let was_in_comment = scanner.in_comment;
                let mut first_comment: Option<SourceSpan> = None;
                let command = scan_line(raw, &mut input, &mut next, &mut scanner, |range| {
                    let span = source
                        .span(start_offset + range.start..start_offset + range.end)
                        .unwrap();
                    if first_comment
                        .as_ref()
                        .is_none_or(|first| span.bytes().start < first.bytes().start)
                    {
                        first_comment = Some(span.clone());
                    }
                    document.comments.push(span);
                });
                if scanner.in_comment && !was_in_comment {
                    comment_open = first_comment;
                } else if !scanner.in_comment {
                    comment_open = None;
                }
                command
            };
            let Some(command) = command else { continue };
            let (opening_tag, tag) = frame_tags(&command);
            let opening_dialect = Dialect::from_opening(opening_tag);
            // Java recognizes opening keywords before joining command
            // fragments. Closing keywords can be reconstructed by that join.
            if opening_dialect.is_some() && opening_dialect != raw_opening {
                continue;
            }

            let range = command.authored_range();
            let span = source
                .span(start_offset + range.start..start_offset + range.end)
                .unwrap();
            let body_end = if yaml_frames.is_some() {
                start_offset
            } else {
                span.bytes().start
            };
            if let Some(dialect) = opening_dialect {
                commented_end = None;
                if let Some((opening, body, previous)) = start {
                    document.push_unclosed(opening, body, body_end, previous);
                    document
                        .blocks
                        .last_mut()
                        .unwrap()
                        .diagnostics
                        .extend(comment_diagnostic);
                }
                if dialect.is_data() {
                    scanner = CommentScanner::default();
                    comment_open = None;
                }
                yaml_frames = (dialect == Dialect::Yaml)
                    .then(|| crate::data::LiteralFrames::new(&source.text()[next..]));
                start = Some((span.bytes().start, next, dialect));
            } else if let Some((opening, body, dialect)) =
                start.filter(|(_, _, dialect)| dialect.closing() == tag)
            {
                start = None;
                yaml_frames = None;
                commented_end = (raw_tag != tag).then_some(dialect.closing());
                document.blocks.push(AuthoredBlock {
                    span: source.span(opening..span.bytes().end).unwrap(),
                    body: source.span(body..body_end).unwrap(),
                    diagnostics: comment_diagnostic.into_iter().collect(),
                    dialect,
                });
            } else if commented_end == Some(tag) {
                // Java ignores a redundant explicit close after a comment-affected close.
                commented_end = None;
            } else if !in_data
                && matches!(
                    tag,
                    "@enduml" | "@endcreole" | "@endfiles" | "@endjson" | "@endyaml"
                )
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
            if let Some(span) = comment_open {
                document
                    .blocks
                    .last_mut()
                    .unwrap()
                    .diagnostics
                    .push(unterminated_comment(span));
            }
        }
        document
            .comments
            .sort_unstable_by_key(|span| span.bytes().start);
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

fn frame_tags(raw: &str) -> (&str, &str) {
    let tag = raw.split_whitespace().next().unwrap_or_default();
    let opening = if uml_header(raw.trim_start()).is_some() {
        "@startuml"
    } else {
        tag
    };
    (opening, tag)
}

fn is_frame(raw: &str) -> bool {
    let (_, tag) = frame_tags(raw);
    physical_opening(raw).is_some()
        || matches!(
            tag,
            "@enduml" | "@endcreole" | "@endfiles" | "@endjson" | "@endyaml"
        )
}

fn physical_opening(raw: &str) -> Option<Dialect> {
    let raw = raw.trim_start();
    if !raw.starts_with("@start") {
        return None;
    }
    let (opening, _) = frame_tags(raw);
    Dialect::from_opening(opening).or_else(|| {
        // A trailing edge comment may start immediately after the keyword.
        let (marker, _) = raw.split_once("/'")?;
        Dialect::from_opening(marker)
    })
}

fn unterminated_comment(span: SourceSpan) -> Diagnostic {
    Diagnostic::located(
        DiagnosticKind::Syntax,
        "Unterminated PlantUML block comment",
        span,
    )
}

/// Yields trimmed commands with their authored byte ranges and the next line's offset.
pub(crate) fn lines(
    source: &SourceFile,
    span: SourceSpan,
) -> impl Iterator<Item = (ScannedLine<'_>, SourceSpan, usize)> {
    let mut offset = span.bytes().start;
    let mut scanner = CommentScanner::default();
    let mut input = source
        .slice(&span)
        .unwrap()
        .split_inclusive('\n')
        .peekable();
    std::iter::from_fn(move || {
        while let Some(raw) = input.next() {
            let start = offset;
            if let Some(command) = scan_line(raw, &mut input, &mut offset, &mut scanner, |_| {}) {
                let range = command.authored_range();
                let span = source.span(start + range.start..start + range.end).unwrap();
                return Some((command, span, offset));
            }
        }
        None
    })
}

fn scan_line<'a>(
    raw: &'a str,
    input: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>,
    offset: &mut usize,
    scanner: &mut CommentScanner,
    mut comment: impl FnMut(Range<usize>),
) -> Option<ScannedLine<'a>> {
    let line_start = *offset;
    *offset += raw.len();
    let raw = raw.trim_end_matches(['\r', '\n']);
    if !continued(raw) {
        let mut line = scanner.scan(raw, comment)?;
        line.uml_opening_before_comments = physical_opening(raw) == Some(Dialect::Uml);
        return Some(line);
    }

    // PlantUML filters comments from continuation lines before joining the
    // raw command. The first line is scanned only after the join.
    let mut text = raw.to_owned();
    let mut parts = Vec::new();
    parts.push(0..raw.len());
    let mut continuation = CommentScanner::default();
    while continued(&text) {
        let Some(next) = input.peek().copied() else {
            break;
        };
        if is_frame(next) {
            break;
        }
        input.next();
        let at = *offset - line_start;
        *offset += next.len();
        let Some(tail) = continuation.scan_inner(next, false, |part| {
            comment(at + part.start..at + part.end);
        }) else {
            continue;
        };
        text.pop();
        let last = parts.last_mut().unwrap();
        last.end -= 1;
        if last.start == last.end {
            parts.pop();
        }
        text.push_str(tail.text());
        let range = tail.authored_range();
        if tail.fragments.is_empty() {
            if !range.is_empty() {
                parts.push(at + range.start..at + range.end);
            }
        } else {
            parts.extend(
                tail.fragments
                    .into_iter()
                    .map(|part| at + part.start..at + part.end),
            );
        }
    }

    let scanned = scanner.scan(&text, |range| {
        for part in project(&parts, range) {
            comment(part);
        }
    })?;
    let fragments: Vec<_> = if scanned.fragments.is_empty() {
        project(&parts, scanned.authored_range()).collect()
    } else {
        scanned
            .fragments
            .iter()
            .flat_map(|part| project(&parts, part.clone()))
            .collect()
    };
    let range = fragments.first()?.start..fragments.last()?.end;
    Some(ScannedLine {
        text: Cow::Owned(scanned.text.into_owned()),
        range,
        fragments,
        uml_opening_before_comments: physical_opening(&text) == Some(Dialect::Uml),
    })
}

fn continued(line: &str) -> bool {
    line.ends_with('\\') && !line.ends_with("\\\\")
}

/// Projects a range in concatenated text onto the byte ranges it came from.
pub(super) fn project(
    parts: &[Range<usize>],
    visible: Range<usize>,
) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut position = 0;
    parts.iter().filter_map(move |part| {
        let end = position + part.len();
        let from = visible.start.max(position);
        let to = visible.end.min(end);
        let result =
            (from < to).then(|| part.start + (from - position)..part.start + (to - position));
        position = end;
        result
    })
}

pub(crate) struct ScannedLine<'a> {
    text: Cow<'a, str>,
    range: Range<usize>,
    fragments: Vec<Range<usize>>,
    // Include frame selection follows continuation joining and precedes
    // inner comment removal from the joined command.
    pub(super) uml_opening_before_comments: bool,
}

impl ScannedLine<'_> {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn authored_range(&self) -> Range<usize> {
        self.range.clone()
    }

    /// Surviving fragments relative to the authored command envelope.
    pub(crate) fn into_parts(self) -> (String, Vec<Range<usize>>) {
        let start = self.range.start;
        let fragments = self
            .fragments
            .into_iter()
            .map(|range| range.start - start..range.end - start)
            .collect();
        (self.text.into_owned(), fragments)
    }
}

impl Deref for ScannedLine<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.text()
    }
}

#[derive(Default)]
pub(crate) struct CommentScanner {
    in_comment: bool,
}

impl CommentScanner {
    pub(crate) fn scan<'a>(
        &mut self,
        raw: &'a str,
        comment: impl FnMut(Range<usize>),
    ) -> Option<ScannedLine<'a>> {
        self.scan_inner(raw, true, comment)
    }

    fn scan_inner<'a>(
        &mut self,
        raw: &'a str,
        trim: bool,
        mut comment: impl FnMut(Range<usize>),
    ) -> Option<ScannedLine<'a>> {
        let line = raw.trim_end_matches(['\r', '\n']);
        let inner = visible_range(line, java_trim_space);
        if self.in_comment {
            let close = if trim {
                visible_range(line, |ch| matches!(ch, ' ' | '\t' | '\r' | '\n' | '\0'))
            } else {
                inner.clone()
            };
            self.in_comment = !line[close].ends_with("'/");
            if !inner.is_empty() {
                comment(0..inner.end);
            }
            return None;
        }

        // TIM's line classifier recognizes a different whitespace set from
        // the inner-comment pass and the filter on continuation tails.
        let classified = if trim {
            visible_range(line, |ch| ch == '\u{a0}' || matches!(ch, ' ' | '\t'..='\r'))
        } else {
            inner.clone()
        };
        let visible = &line[classified.clone()];
        let starts_block = visible.starts_with("/'");
        if visible.starts_with('\'')
            || starts_block && visible.ends_with("'/") && (!trim || visible.len() >= 4)
        {
            comment(classified);
            return None;
        }
        if starts_block && !line.contains("'/") {
            self.in_comment = true;
            comment(classified);
            return None;
        }

        // Strip a single edge comment. In /'/ the slash belongs to both
        // delimiters, and Java uses the first close even in that case.
        let mut start = 0;
        let mut end = line.len();
        let visible = &line[inner.clone()];
        if visible.starts_with("/'") {
            if let Some(close) = visible.find("'/") {
                start = inner.start + close + 2;
                comment(inner.start..start);
            }
        } else if visible.ends_with("'/") {
            if let Some(open) = visible.rfind("/'") {
                end = inner.start + open;
            }
        }

        // Special comments splice zero bytes, including inside quoted text.
        // Match Java's ASCII [-\w]* tag without treating malformed tags as comments.
        let mut parts = Vec::new();
        let mut cursor = start;
        let mut part_start = start;
        while let Some(open) = line[cursor..end].find("/'''") {
            let open = cursor + open;
            let tag = open + 4;
            let len = line.as_bytes()[tag..end]
                .iter()
                .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                .count();
            cursor = tag + len;
            if line[cursor..end].starts_with("'''/") {
                parts.push(part_start..open);
                cursor += 4;
                comment(open..cursor);
                part_start = cursor;
            }
        }
        if end < inner.end {
            comment(end..inner.end);
        }
        if parts.is_empty() {
            return borrowed_line(line, start..end, trim);
        }
        parts.push(part_start..end);
        join_parts(line, parts, trim)
    }
}

fn java_trim_space(ch: char) -> bool {
    ch <= ' '
}

fn visible_range(line: &str, whitespace: impl Fn(char) -> bool) -> Range<usize> {
    let tail = line.trim_start_matches(&whitespace);
    let start = line.len() - tail.len();
    start..start + tail.trim_end_matches(whitespace).len()
}

fn borrowed_line(line: &str, mut range: Range<usize>, trim: bool) -> Option<ScannedLine<'_>> {
    let visible = &line[range.clone()];
    let text = if trim { visible.trim() } else { visible };
    if trim {
        if text.is_empty() {
            return None;
        }
        range.start += visible.len() - visible.trim_start().len();
        range.end = range.start + text.len();
    }
    Some(ScannedLine {
        text: Cow::Borrowed(text),
        range,
        fragments: Vec::new(),
        uml_opening_before_comments: false,
    })
}

fn join_parts(line: &str, mut parts: Vec<Range<usize>>, trim: bool) -> Option<ScannedLine<'_>> {
    // Drop whitespace at the outside of the command, leaving whitespace at
    // splice points untouched.
    if trim {
        let first = parts
            .iter()
            .position(|part| !line[part.clone()].trim().is_empty())?;
        let last = parts
            .iter()
            .rposition(|part| !line[part.clone()].trim().is_empty())?;
        parts.truncate(last + 1);
        parts.drain(..first);
        parts[0].start = parts[0].end - line[parts[0].clone()].trim_start().len();
        let last = parts.last_mut().unwrap();
        last.end = last.start + line[last.clone()].trim_end().len();
    }
    parts.retain(|part| !part.is_empty());
    if parts.len() <= 1 {
        return borrowed_line(line, parts.pop().unwrap_or(0..0), trim);
    }
    let text = parts.iter().map(|part| &line[part.clone()]).collect();
    let range = parts[0].start..parts.last().unwrap().end;
    Some(ScannedLine {
        text: Cow::Owned(text),
        range,
        fragments: parts,
        uml_opening_before_comments: false,
    })
}
