mod compatibility;

use std::{iter, ops::Range};

use diagrs_core::{Diagnostic, DiagnosticKind, Origin, SourceFile, SourceSpan};
use diagrs_data::{Data, Member, Value, ValueId, ValueKind};
use saphyr_parser::{BufferedInput, Event, Marker, Parser, ScalarStyle, ScanError, Span};

type FrameEvents<'a> = Parser<'a, BufferedInput<Box<dyn Iterator<Item = char> + 'a>>>;

/// Checks successive physical lines against YAML's quoted and block scalar spans.
pub(crate) struct LiteralFrames<'a> {
    events: FrameEvents<'a>,
    retry_body: Option<&'a str>,
    line: usize,
    leading_lines: usize,
    quote_at_eof: Option<bool>,
}

impl<'a> LiteralFrames<'a> {
    pub(crate) fn new(body: &'a str) -> Self {
        let preamble = &body[..style_preamble(body)];
        let lines = preamble.split_inclusive('\n').count();
        let body = &body[preamble.len()..];
        let starting_lines = move || iter::repeat_n('\n', lines);
        Self {
            events: Parser::new_from_iter(Box::new(starting_lines().chain(body.chars()))),
            retry_body: Some(body),
            line: 0,
            leading_lines: lines,
            quote_at_eof: None,
        }
    }

    pub(crate) fn advance(&mut self, frame_column: Option<usize>, incomplete_input: bool) -> bool {
        self.line += 1;
        let Some(column) = frame_column else {
            return false;
        };
        if let Some(quote_at_eof) = self.quote_at_eof {
            return incomplete_input && quote_at_eof;
        }
        let position = (self.line, column);
        while let Some(result) = self.events.peek() {
            let (event, span) = match result {
                Ok(event) => event,
                Err(error) => {
                    // A pipe prefix can end at an apparent frame line
                    // before its quote closes.
                    let quote_at_eof = error.info()
                        == "while scanning a quoted scalar, found unexpected end of stream";
                    if !quote_at_eof {
                        if let Some(body) = self.retry_body.take() {
                            self.events = Parser::new_from_iter(Box::new(
                                iter::repeat_n('\n', self.leading_lines)
                                    .chain(compatibility::framing_chars(body)),
                            ));
                            continue;
                        }
                    }
                    self.quote_at_eof = Some(quote_at_eof);
                    return incomplete_input && quote_at_eof;
                }
            };
            if position < (span.end.line(), span.end.col()) {
                return (span.start.line(), span.start.col()) <= position
                    && matches!(
                        event,
                        Event::Scalar(
                            _,
                            ScalarStyle::Literal
                                | ScalarStyle::Folded
                                | ScalarStyle::SingleQuoted
                                | ScalarStyle::DoubleQuoted,
                            ..
                        )
                    );
            }
            self.events.next();
        }
        false
    }
}

/// Styles are recognized in the preamble before the first YAML data line.
/// Column-zero tags distinguish authored style commands from scalar text.
pub(super) fn style_preamble(body: &str) -> usize {
    let mut in_style = false;
    let mut offset = 0;
    let mut end = 0;
    for raw in body.split_inclusive('\n') {
        offset += raw.len();
        if in_style {
            in_style = raw.trim() != "</style>";
        } else if raw.trim_end() == "<style>" {
            in_style = true;
        } else if raw.trim().is_empty() || raw.trim_start().starts_with('#') {
            continue;
        } else {
            break;
        }
        end = offset;
    }
    end
}

pub(super) fn parse(
    source: &SourceFile,
    start: usize,
    body: &str,
    max_bytes: usize,
) -> Result<Data, Diagnostic> {
    if body.len() > max_bytes {
        return Err(Diagnostic::located(
            DiagnosticKind::ExpansionLimit,
            "YAML body exceeds the input byte limit",
            source.span(start..start + body.len()).unwrap(),
        ));
    }
    let mut input = Input {
        source,
        start,
        body,
        extensions: Vec::new(),
        offsets: (!body.is_ascii()).then(|| {
            body.char_indices()
                .map(|(byte, _)| byte)
                .chain([body.len()])
                .collect()
        }),
    };
    let result = parse_input(&input, body);
    if !matches!(
        &result,
        Err(error) if matches!(error.kind, DiagnosticKind::Syntax | DiagnosticKind::Unsupported)
    ) {
        return result;
    }
    input.extensions = compatibility::confirm(&input);
    if input.extensions.is_empty() {
        return result;
    }
    let normalized = compatibility::normalize(body, &input.extensions);
    parse_input(&input, &normalized)
}

fn parse_input(input: &Input<'_>, body: &str) -> Result<Data, Diagnostic> {
    // Pull events to apply the depth limit before requesting deeper nodes.
    // The character iterator keeps marker units consistent for UTF-8 input.
    let mut parser = Lowering {
        input,
        events: Parser::new_from_iter(body.chars()),
        values: Vec::new(),
    };
    let (Event::StreamStart, _) = parser.next()? else {
        unreachable!("Saphyr begins with StreamStart");
    };
    let (event, span) = parser.next()?;
    if !matches!(event, Event::DocumentStart(_)) {
        return Err(parser
            .input
            .error(DiagnosticKind::Syntax, "Expected a YAML document", span));
    }
    let (event, span) = parser.next()?;
    if !matches!(event, Event::MappingStart(..) | Event::SequenceStart(..)) {
        return Err(parser.input.error(
            DiagnosticKind::Unsupported,
            "Expected a YAML mapping or sequence at the document root",
            span,
        ));
    }
    let root = parser.value(event, span, 0)?;
    let (Event::DocumentEnd, _) = parser.next()? else {
        unreachable!("Saphyr ends each document with DocumentEnd");
    };
    let (event, span) = parser.next()?;
    if event != Event::StreamEnd {
        return Err(parser.input.error(
            DiagnosticKind::Unsupported,
            "Multiple YAML documents are unsupported",
            span,
        ));
    }
    Ok(Data {
        root,
        values: parser.values,
    })
}

struct Input<'a> {
    source: &'a SourceFile,
    start: usize,
    body: &'a str,
    offsets: Option<Vec<usize>>,
    extensions: Vec<Range<usize>>,
}

impl Input<'_> {
    fn offset(&self, marker: Marker) -> usize {
        self.offsets.as_ref().map_or_else(
            || marker.index().min(self.body.len()),
            |offsets| {
                offsets
                    .get(marker.index())
                    .copied()
                    .unwrap_or(self.body.len())
            },
        )
    }

    fn location(&self, span: Span) -> SourceSpan {
        self.location_from(self.offset(span.start), span.end)
    }

    fn location_from(&self, start: usize, end: Marker) -> SourceSpan {
        let end = self.offset(end).max(start);
        self.source
            .span(self.start + start..self.start + end)
            .unwrap()
    }

    fn extension(&self, span: Span) -> Option<&str> {
        let start = self.offset(span.start);
        let index = self
            .extensions
            .binary_search_by_key(&start, |range| range.start)
            .ok()?;
        let range = &self.extensions[index];
        (range.end == self.offset(span.end)).then(|| &self.body[range.clone()])
    }

    fn sequence_start(&self, span: Span, first_item: Span) -> usize {
        let start = self.offset(span.start);
        if span.start != span.end
            || (span.start != first_item.start && block_entry(&self.body[start..]))
        {
            return start;
        }
        // Saphyr's indentless sequence marker follows the first dash and
        // may also follow a comment before the first item.
        let prefix = self.body[..start].rsplit(['\r', '\n']).next().unwrap();
        let entry = prefix.trim_start_matches([' ', '\t']);
        if block_entry(entry) {
            start - entry.len()
        } else {
            start
        }
    }

    fn error(&self, kind: DiagnosticKind, message: impl Into<String>, span: Span) -> Diagnostic {
        let mut location = self.location(span);
        let start = self.offset(span.start);
        if location.bytes().is_empty() {
            if let Some(ch) = self.body[start..].chars().next() {
                location = self
                    .source
                    .span(self.start + start..self.start + start + ch.len_utf8())
                    .unwrap();
            }
        }
        Diagnostic::located(kind, message, location)
    }
}

fn block_entry(text: &str) -> bool {
    text.strip_prefix('-')
        .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t', '\r', '\n']))
}

struct Lowering<'a, E> {
    input: &'a Input<'a>,
    events: E,
    values: Vec<Value>,
}

impl<'a, E: Iterator<Item = Result<(Event<'a>, Span), ScanError>>> Lowering<'a, E> {
    fn next(&mut self) -> Result<(Event<'a>, Span), Diagnostic> {
        self.events
            .next()
            .expect("Saphyr ends with StreamEnd or a scan error")
            .map_err(|error| {
                self.input.error(
                    DiagnosticKind::Syntax,
                    format!("Invalid YAML: {}", error.info()),
                    Span::empty(*error.marker()),
                )
            })
    }

    fn value(
        &mut self,
        event: Event<'a>,
        mut span: Span,
        depth: usize,
    ) -> Result<ValueId, Diagnostic> {
        if depth >= super::MAX_DATA_DEPTH {
            return Err(self.input.error(
                DiagnosticKind::ExpansionLimit,
                "YAML nesting limit exceeded",
                span,
            ));
        }
        let mut start = self.input.offset(span.start);
        let kind = match event {
            Event::Scalar(text, style, 0, None) => match self.input.extension(span) {
                Some(authored) => ValueKind::String(authored.to_owned()),
                None => scalar(text.into_owned(), style),
            },
            Event::SequenceStart(0, None) => {
                let mut items = Vec::new();
                loop {
                    let (event, item_span) = self.next()?;
                    if event == Event::SequenceEnd {
                        span.end = item_span.end;
                        break;
                    }
                    if items.is_empty() {
                        start = self.input.sequence_start(span, item_span);
                    }
                    items.push(self.value(event, item_span, depth + 1)?);
                }
                ValueKind::Array(items)
            }
            Event::MappingStart(0, None) => {
                let mut members = Vec::new();
                loop {
                    let (event, key_span) = self.next()?;
                    if event == Event::MappingEnd {
                        span.end = key_span.end;
                        break;
                    }
                    let Event::Scalar(key, _, 0, None) = event else {
                        return Err(self.input.error(
                            DiagnosticKind::Unsupported,
                            "Expected an untagged scalar YAML key",
                            key_span,
                        ));
                    };
                    let (event, value_span) = self.next()?;
                    members.push(Member {
                        key: self
                            .input
                            .extension(key_span)
                            .map_or_else(|| key.into_owned(), str::to_owned),
                        key_origin: Origin::direct(self.input.location(key_span)),
                        value: self.value(event, value_span, depth + 1)?,
                    });
                }
                ValueKind::Object(members)
            }
            _ => {
                return Err(self.input.error(
                    DiagnosticKind::Unsupported,
                    "YAML anchors, aliases and tags are unsupported",
                    span,
                ));
            }
        };
        let id = ValueId(self.values.len());
        self.values.push(Value {
            kind,
            origin: Origin::direct(self.input.location_from(start, span.end)),
        });
        Ok(id)
    }
}

fn scalar(text: String, style: ScalarStyle) -> ValueKind {
    if style != ScalarStyle::Plain {
        return ValueKind::String(text);
    }
    match text.as_str() {
        "true" | "True" | "TRUE" => ValueKind::Boolean(true),
        "false" | "False" | "FALSE" => ValueKind::Boolean(false),
        "" | "~" | "null" | "Null" | "NULL" => ValueKind::Null,
        _ if is_number(&text) => ValueKind::Number(text),
        _ => ValueKind::String(text),
    }
}

// YAML 1.2 Core Schema numeric forms, recognized without numeric conversion.
fn is_number(text: &str) -> bool {
    if let Some(hex) = text.strip_prefix("0x") {
        return !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    if let Some(octal) = text.strip_prefix("0o") {
        return !octal.is_empty() && octal.bytes().all(|b| matches!(b, b'0'..=b'7'));
    }
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if matches!(unsigned, ".inf" | ".Inf" | ".INF") || matches!(text, ".nan" | ".NaN" | ".NAN") {
        return true;
    }
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    let mantissa = match unsigned.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => {
            let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
            if exponent.is_empty() || !digits(exponent) {
                return false;
            }
            mantissa
        }
        None => unsigned,
    };
    match mantissa.split_once('.') {
        Some((whole, fraction)) => {
            (!whole.is_empty() || !fraction.is_empty()) && digits(whole) && digits(fraction)
        }
        None => !mantissa.is_empty() && digits(mantissa),
    }
}
