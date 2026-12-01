use std::collections::HashMap;

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Family, Origin, SourceFile};
use diagrs_data::{
    Data, Entry, EntryId, EntryKind, FileTree, Files, Member, StructuredData, Value, ValueId,
    ValueKind,
};

use crate::{AuthoredBlock, Dialect};

pub(crate) fn analyze(source: &SourceFile, block: &AuthoredBlock) -> Block {
    let body = source.slice(&block.body).unwrap();
    let start = block.body.bytes().start;
    match block.dialect {
        Dialect::Files => files(source, block, body, start),
        Dialect::Json => {
            let parser = Json {
                source,
                body,
                start,
                cursor: 0,
                values: Vec::new(),
            };
            match parser.parse() {
                Ok(data) => Block::new::<StructuredData>(block.span.clone(), data),
                Err(diagnostic) => {
                    Block::unavailable(Some(StructuredData::KEY), block.span.clone(), diagnostic)
                }
            }
            .with_diagnostics(block.diagnostics().iter().cloned())
        }
        _ => unreachable!("only standalone data reaches this parser"),
    }
}

fn files(source: &SourceFile, block: &AuthoredBlock, body: &str, start: usize) -> Block {
    let mut model = FileTree::default();
    let mut directories = HashMap::new();
    let mut diagnostics = block.diagnostics().to_vec();
    let mut offset = start;
    for raw in body.split_inclusive('\n') {
        let path = raw.trim();
        let leading = raw.len() - raw.trim_start().len();
        let mut segment_start = offset + leading;
        offset += raw.len();
        if path.is_empty() {
            continue;
        }
        if !path.starts_with('/') {
            diagnostics.push(Diagnostic::located(
                DiagnosticKind::Unsupported,
                "Expected a slash-prefixed Files path",
                source
                    .span(segment_start..segment_start + path.len())
                    .unwrap(),
            ));
            continue;
        }

        let mut parent = None;
        let mut segments = path.split('/').peekable();
        while let Some(segment) = segments.next() {
            let begin = segment_start;
            segment_start += segment.len() + 1;
            if segment.is_empty() {
                continue;
            }
            let directory = segments.peek().is_some();
            let id = EntryId(model.entries.len());
            if directory {
                let first = *directories.entry((parent, segment)).or_insert(id);
                if first != id {
                    parent = Some(first);
                    continue;
                }
            }
            model.entries.push(Entry {
                parent,
                kind: if directory {
                    EntryKind::Directory
                } else {
                    EntryKind::File
                },
                name: segment.to_owned(),
                origin: Origin::direct(source.span(begin..begin + segment.len()).unwrap()),
            });
            parent = Some(id);
        }
    }
    Block::new::<Files>(block.span.clone(), model).with_diagnostics(diagnostics)
}

// The parser walks authored bytes so repeated keys and number lexemes survive.
// serde_json decodes individual quoted tokens, including Unicode escapes.
struct Json<'a> {
    source: &'a SourceFile,
    body: &'a str,
    start: usize,
    cursor: usize,
    values: Vec<Value>,
}

impl Json<'_> {
    fn parse(mut self) -> Result<Data, Diagnostic> {
        self.space();
        if !matches!(self.peek(), Some(b'{' | b'[')) {
            return Err(self.error("Expected a JSON object or array"));
        }
        let root = self.value(0)?;
        self.space();
        if self.peek().is_some() {
            return Err(self.error("Unexpected content after the JSON document"));
        }
        Ok(Data {
            root,
            values: self.values,
        })
    }

    fn value(&mut self, depth: usize) -> Result<ValueId, Diagnostic> {
        const MAX_DEPTH: usize = 128;
        self.space();
        if depth >= MAX_DEPTH {
            return Err(self.error("JSON nesting limit exceeded"));
        }
        let start = self.cursor;
        let kind = match self.peek() {
            Some(b'{') => ValueKind::Object(self.collection(b'}', |parser| {
                let start = parser.cursor;
                let key = parser.string()?;
                let key_origin = parser.origin(start);
                parser.space();
                if !parser.take(b':') {
                    return Err(parser.error("Expected ':' after the object key"));
                }
                Ok(Member {
                    key,
                    key_origin,
                    value: parser.value(depth + 1)?,
                })
            })?),
            Some(b'[') => {
                ValueKind::Array(self.collection(b']', |parser| parser.value(depth + 1))?)
            }
            Some(b'"') => ValueKind::String(self.string()?),
            Some(b'0'..=b'9' | b'-') => ValueKind::Number(self.number()?),
            Some(b't') if self.keyword("true") => ValueKind::Boolean(true),
            Some(b'f') if self.keyword("false") => ValueKind::Boolean(false),
            Some(b'n') if self.keyword("null") => ValueKind::Null,
            _ => return Err(self.error("Expected a JSON value")),
        };
        let id = ValueId(self.values.len());
        self.values.push(Value {
            kind,
            origin: self.origin(start),
        });
        Ok(id)
    }

    fn collection<T>(
        &mut self,
        close: u8,
        mut item: impl FnMut(&mut Self) -> Result<T, Diagnostic>,
    ) -> Result<Vec<T>, Diagnostic> {
        self.cursor += 1;
        self.space();
        let mut items = Vec::new();
        if self.take(close) {
            return Ok(items);
        }
        loop {
            items.push(item(self)?);
            self.space();
            if self.take(close) {
                return Ok(items);
            }
            if !self.take(b',') {
                return Err(self.error("Expected ',' or the closing delimiter"));
            }
            self.space();
        }
    }

    fn string(&mut self) -> Result<String, Diagnostic> {
        let start = self.cursor;
        if !self.take(b'"') {
            return Err(self.error("Expected a quoted JSON string"));
        }
        let mut escaped = false;
        while let Some(ch) = self.body[self.cursor..].chars().next() {
            if ch <= '\u{001f}' {
                return Err(self.error("Unescaped control character in JSON string"));
            }
            self.cursor += ch.len_utf8();
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                return serde_json::from_str(&self.body[start..self.cursor]).map_err(|_| {
                    Diagnostic::located(
                        DiagnosticKind::Syntax,
                        "Invalid JSON string escape",
                        self.origin(start).authored,
                    )
                });
            }
        }
        Err(self.error("Unterminated JSON string"))
    }

    fn number(&mut self) -> Result<String, Diagnostic> {
        let start = self.cursor;
        self.take(b'-');
        if !self.take(b'0') {
            self.digits()?;
        }
        if self.take(b'.') {
            self.digits()?;
        }
        if self.take(b'e') || self.take(b'E') {
            if !self.take(b'+') {
                self.take(b'-');
            }
            self.digits()?;
        }
        Ok(self.body[start..self.cursor].to_owned())
    }

    fn digits(&mut self) -> Result<(), Diagnostic> {
        let start = self.cursor;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.cursor += 1;
        }
        if self.cursor == start {
            return Err(self.error("Expected a digit in the JSON number"));
        }
        Ok(())
    }

    fn keyword(&mut self, word: &str) -> bool {
        if self.body[self.cursor..].starts_with(word) {
            self.cursor += word.len();
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<u8> {
        self.body.as_bytes().get(self.cursor).copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.cursor += 1;
        }
    }

    fn origin(&self, start: usize) -> Origin {
        Origin::direct(
            self.source
                .span(self.start + start..self.start + self.cursor)
                .unwrap(),
        )
    }

    fn error(&self, message: &str) -> Diagnostic {
        let start = self.start + self.cursor;
        let len = self.body[self.cursor..]
            .chars()
            .next()
            .map_or(0, char::len_utf8);
        Diagnostic::located(
            DiagnosticKind::Syntax,
            message,
            self.source.span(start..start + len).unwrap(),
        )
    }
}
