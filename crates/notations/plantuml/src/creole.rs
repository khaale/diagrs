//! Lower Creole only inside a label or a text payload selected by the diagram parser.
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

use diagrs_core::{
    rich_text::{
        Baseline, Decoration, IconTint, ImageAlignment, ImagePlacement, Inline, Inlines, ListItem,
        Located, RichBlock, RichDocument, RuleKind, TableBorder, TableCell, TableRow, TextAlign,
        TextAsset, TextOrigin, TextStyle, TreeItem,
    },
    ExpansionSpan,
};

use crate::{
    styles::{ink_color, rgb},
    ExpandedBlock,
};

pub(crate) fn standalone(expanded: &ExpandedBlock) -> crate::ast::Ast<'_> {
    use crate::ast::{shared::Command, Ast, DiagramKind, Node, NodeKind};
    let mut nodes = Vec::new();
    if let Some(first) = expanded
        .origin_map()
        .iter()
        .find(|entry| entry.diagnostic.is_none())
    {
        nodes.push(Node {
            span: first.expanded.clone(),
            multiline: None,
            kind: NodeKind::Shared(Command::Annotation {
                binding: Default::default(),
                note_shape: Default::default(),
                kind: diagrs_core::AnnotationKind::Caption,
                placement: String::new(),
                targets: Vec::new(),
                color: None,
                text: String::new(),
            }),
        });
    }
    nodes.extend(expanded.origin_map().iter().map(|entry| Node {
        span: entry.expanded.clone(),
        multiline: None,
        kind: if let Some(diagnostic) = &entry.diagnostic {
            NodeKind::Recovery {
                diagnostic: diagnostic.clone(),
            }
        } else {
            NodeKind::Shared(Command::TextLine(
                expanded.text().slice(&entry.expanded).unwrap().to_owned(),
            ))
        },
    }));
    Ast {
        expanded,
        nodes,
        family: DiagramKind::Component,
    }
}

/// PlantUML's icon catalog commands produce a text document with no diagram elements.
pub(crate) fn catalog_document(
    expanded: &ExpandedBlock,
) -> Option<diagrs_core::Annotation<diagrs_structural::ElementId>> {
    let [entry] = expanded.origin_map() else {
        return None;
    };
    if entry.diagnostic.is_some() {
        return None;
    }
    let raw = expanded.text().slice(&entry.expanded)?;
    let (heading, prefix, names): (&str, char, Vec<_>) =
        if let Some(block) = raw.strip_prefix("emoji ") {
            let block = block.trim().to_ascii_lowercase();
            if !matches!(
                block.as_str(),
                "26" | "27" | "1f3" | "1f4" | "1f5" | "1f6" | "1f9"
            ) {
                return None;
            }
            ("Emoji", ':', crate::icons::emoji_block(&block).collect())
        } else if raw == "listopeniconic" {
            ("Open Iconic", '&', crate::icons::named_icons().collect())
        } else if let Some(name) = raw.strip_prefix("openiconic ") {
            ("Open Iconic", '&', vec![name.trim()])
        } else {
            return None;
        };
    let origins = vec![TextOrigin {
        source: Some(entry.origin.authored.clone()),
        expanded: Some(entry.expanded.clone()),
        origin: entry.origin.clone(),
    }];
    let text = |value: &str| Located {
        value: Inline::Text(value.to_owned()),
        origins: origins.clone(),
    };
    let rows = names
        .chunks(4)
        .map(|row| TableRow {
            origins: origins.clone(),
            background: None,
            border: TableBorder::Hidden,
            cells: row
                .iter()
                .map(|name| {
                    let key = if prefix == ':' {
                        format!(":{name}:")
                    } else {
                        format!("&{name}")
                    };
                    let mut content = Vec::new();
                    if let Some(value) = asset(&key) {
                        content.push(Located {
                            value,
                            origins: origins.clone(),
                        });
                    }
                    content.push(text(&format!(" {name}")));
                    TableCell {
                        content,
                        ..TableCell::default()
                    }
                })
                .collect(),
        })
        .collect();
    let document = RichDocument {
        blocks: vec![
            Located {
                value: RichBlock::Heading {
                    level: 2,
                    content: vec![text(heading)],
                },
                origins: origins.clone(),
            },
            Located {
                value: RichBlock::Table(rows),
                origins,
            },
        ],
    };
    Some(diagrs_core::Annotation {
        kind: diagrs_core::AnnotationKind::Caption,
        placement: String::new(),
        targets: Vec::new(),
        without_leader: false,
        note_shape: Default::default(),
        note_alias: None,
        suppressed: false,
        text: raw.to_owned(),
        display: document.plain_text(),
        style: Default::default(),
        links: Vec::new(),
        rich: Some(document),
        origin: entry.origin.clone(),
    })
}

pub(crate) struct LabelSource<'a> {
    expanded: &'a ExpandedBlock,
    pieces: Vec<(Range<usize>, ExpansionSpan)>,
    pub text: String,
}

impl<'a> LabelSource<'a> {
    pub fn new(expanded: &'a ExpandedBlock) -> Self {
        Self {
            expanded,
            pieces: Vec::new(),
            text: String::new(),
        }
    }

    pub fn append(&mut self, label: &str, command: &ExpansionSpan, from_end: bool) {
        self.push(label, command, from_end, false);
    }

    pub fn append_payload_line(&mut self, label: &str, command: &ExpansionSpan) {
        self.append_payload_fragment(label, command, false, true);
    }

    pub fn append_note_line(
        &mut self,
        label: &str,
        command: &ExpansionSpan,
        opening: &ExpansionSpan,
    ) {
        let previous = self.pieces.last().map_or(opening, |(_, span)| span);
        let rows = self.blank_note_rows(previous, command);
        self.text.extend(std::iter::repeat_n('\n', rows));
        self.push(label, command, false, true);
    }

    pub fn finish_note(&mut self, opening: &ExpansionSpan, closing: &ExpansionSpan) {
        let rows = if let Some((_, last)) = self.pieces.last() {
            self.blank_note_rows(last, closing)
        } else {
            self.blank_note_rows(opening, closing).saturating_sub(1)
        };
        self.text.extend(std::iter::repeat_n('\n', rows));
    }

    pub fn append_payload_fragment(
        &mut self,
        label: &str,
        command: &ExpansionSpan,
        from_end: bool,
        preserve_indent: bool,
    ) {
        if let Some((_, previous)) = self.pieces.last() {
            if let Some(gap) = self
                .authored_gap(previous, command)
                .filter(|gap| gap.chars().all(char::is_whitespace))
            {
                let rows = gap
                    .bytes()
                    .filter(|&ch| ch == b'\n')
                    .count()
                    .saturating_sub(1);
                self.text.extend(std::iter::repeat_n('\n', rows));
            }
        }
        self.push(label, command, from_end, preserve_indent);
    }

    fn authored_gap(&self, before: &ExpansionSpan, after: &ExpansionSpan) -> Option<&str> {
        let before = self.expanded.origin(before)?;
        let after = self.expanded.origin(after)?;
        if before.invocations != after.invocations || before.includes != after.includes {
            return None;
        }
        let file = self.expanded.files().iter().find(|file| {
            file.slice(&before.authored).is_some() && file.slice(&after.authored).is_some()
        })?;
        file.text()
            .get(before.authored.bytes().end..after.authored.bytes().start)
    }

    fn blank_note_rows(&self, before: &ExpansionSpan, after: &ExpansionSpan) -> usize {
        let Some(gap) = self.authored_gap(before, after) else {
            return 0;
        };
        // Exclude the two partial lines. Comment lines may sit next to whole
        // blank lines and must not hide those rows from the note.
        let mut lines = gap.split('\n');
        lines.next();
        lines.next_back();
        let mut comments = crate::document::CommentScanner::default();
        lines
            .filter(|line| {
                comments.scan_inner(line, false, |_| {}).is_some() && line.trim().is_empty()
            })
            .count()
    }

    fn push(
        &mut self,
        label: &str,
        command: &ExpansionSpan,
        from_end: bool,
        preserve_indent: bool,
    ) {
        if !self.pieces.is_empty() {
            self.text.push('\n');
        }
        let line = self.expanded.text().slice(command).unwrap();
        let find = |s: &str| {
            if from_end {
                line.rfind(s)
            } else {
                line.match_indices(s)
                    .find_map(|(start, _)| {
                        let end = start + s.len();
                        (start > 0
                            && line.as_bytes()[start - 1] == b'"'
                            && line.as_bytes().get(end) == Some(&b'"'))
                        .then_some(start)
                    })
                    .or_else(|| line.find(s))
            }
        };
        let escaped;
        let (offset, raw) = if let Some(offset) = find(label) {
            (Some(offset), label)
        } else {
            escaped = label.replace('\n', r"\n");
            (find(&escaped), escaped.as_str())
        };
        if preserve_indent {
            if let Some(origin) = self.expanded.origin(command) {
                if let Some(file) = self
                    .expanded
                    .files()
                    .iter()
                    .find(|file| file.slice(&origin.authored).is_some())
                {
                    let prefix = file.text()[..origin.authored.bytes().start]
                        .rsplit('\n')
                        .next()
                        .unwrap();
                    if prefix.chars().all(char::is_whitespace) {
                        self.text.push_str(prefix);
                    }
                }
            }
        }
        let start = self.text.len();
        self.text.push_str(raw);
        let span = offset
            .and_then(|offset| {
                let base = command.bytes().start + offset;
                self.expanded.text().span(base..base + raw.len())
            })
            .unwrap_or_else(|| command.clone());
        self.pieces.push((start..start + raw.len(), span));
    }

    fn located<T>(&self, text: &str, value: T) -> Located<T> {
        let start = text.as_ptr() as usize - self.text.as_ptr() as usize;
        let end = start + text.len();
        let first = self.pieces.partition_point(|(range, _)| range.end <= start);
        let origins = self.pieces[first..]
            .iter()
            .take_while(|(range, _)| range.start < end)
            .filter_map(|(range, span)| {
                let from = range.start.max(start);
                let to = range.end.min(end);
                let bytes = span.bytes();
                let origin = self.expanded.origin(span)?.clone();
                let exact = self.expanded.text().slice(span) == Some(&self.text[range.clone()]);
                let relative = from - range.start..to - range.start;
                let expanded = if exact {
                    self.expanded
                        .text()
                        .span(bytes.start + relative.start..bytes.start + relative.end)
                } else {
                    Some(span.clone())
                };
                let source = expanded
                    .as_ref()
                    .filter(|_| exact)
                    .and_then(|span| self.expanded.exact_authored_span(span));
                Some(TextOrigin {
                    source,
                    expanded,
                    origin,
                })
            })
            .collect();
        Located { value, origins }
    }

    pub fn parse(&self, blocks: bool) -> RichDocument {
        Parser {
            input: self,
            literal_underline: false,
            multiline_note: false,
            member_row: false,
            member_stereotypes: false,
        }
        .document(blocks)
    }

    pub fn parse_multiline_note(&self) -> RichDocument {
        Parser {
            input: self,
            literal_underline: false,
            multiline_note: true,
            member_row: false,
            member_stereotypes: false,
        }
        .document(true)
    }

    pub fn parse_literal(&self) -> RichDocument {
        let mut content = Vec::new();
        for line in self.text.split_inclusive('\n') {
            let body = line.strip_suffix('\n').unwrap_or(line);
            if !body.is_empty() {
                content.push(self.located(body, Inline::Text(body.to_owned())));
            }
            if body.len() != line.len() {
                content.push(self.located(&line[body.len()..], Inline::Break));
            }
        }
        RichDocument {
            blocks: vec![self.located(&self.text, RichBlock::Paragraph(content))],
        }
    }
}

pub(crate) fn generated_label(expanded: &ExpandedBlock, text: String) -> RichDocument {
    let mut source = LabelSource::new(expanded);
    source.text = text;
    source.parse(false)
}

pub(crate) fn label(
    expanded: &ExpandedBlock,
    command: &ExpansionSpan,
    input: &str,
    from_end: bool,
    blocks: bool,
) -> RichDocument {
    let mut source = LabelSource::new(expanded);
    let raw = expanded.text().slice(command).unwrap();
    // Sequence messages normalize authored backslash breaks before lowering.
    // True multiline declarations still have one expansion entry per physical line.
    let bracketed = blocks && raw.ends_with('[');
    if bracketed || input.contains('\n') && !raw.contains(&input.replace('\n', r"\n")) {
        let map = expanded.origin_map();
        let start = map.partition_point(|entry| entry.expanded.bytes().end < command.bytes().end);
        let mut entries = map[start..].iter();
        if bracketed {
            entries.next();
        }
        for (part, entry) in input.split('\n').zip(entries) {
            let full_line = expanded.text().slice(&entry.expanded).unwrap();
            if part == full_line {
                source.append_payload_line(part, &entry.expanded);
            } else {
                source.append(part, &entry.expanded, from_end);
            }
        }
    } else {
        source.append(input, command, from_end);
    }
    source.parse(blocks)
}

pub(crate) fn relation_label(
    expanded: &ExpandedBlock,
    command: &ExpansionSpan,
    input: &str,
) -> RichDocument {
    let mut source = LabelSource::new(expanded);
    source.append(input, command, true);
    // Java structural relationship labels leave Creole underscore markers literal.
    Parser {
        input: &source,
        literal_underline: true,
        multiline_note: false,
        member_row: false,
        member_stereotypes: false,
    }
    .document(false)
}

pub(crate) fn class_member_label(
    expanded: &ExpandedBlock,
    command: &ExpansionSpan,
    raw: &str,
    body: &str,
    marker: Option<&str>,
    stereotypes: bool,
) -> Option<RichDocument> {
    let mut source = LabelSource::new(expanded);
    source.append(raw, command, false);
    let parser = Parser {
        input: &source,
        literal_underline: false,
        multiline_note: false,
        member_row: true,
        member_stereotypes: stereotypes,
    };
    let authored = |slice: &str| {
        let start = slice.as_ptr() as usize - raw.as_ptr() as usize;
        &source.text[start..start + slice.len()]
    };
    let body = authored(body);
    let mut content = Vec::new();
    let mut start = 0;
    // Paired backslashes are literal; only an unpaired one can start a break.
    for (offset, marker) in body.match_indices(r"\n") {
        let preceding = body[..offset]
            .bytes()
            .rev()
            .take_while(|&ch| ch == b'\\')
            .count();
        if preceding % 2 == 0 {
            content.extend(parser.inlines(&body[start..offset], 0));
            start = offset + marker.len();
            content.push(source.located(&body[offset..start], Inline::Break));
        }
    }
    content.extend(parser.inlines(&body[start..], 0));
    let mut document = RichDocument {
        blocks: vec![source.located(body, RichBlock::Paragraph(content))],
    };
    let plain;
    let comparison = if stereotypes {
        plain = body.replace("<<", "«").replace(">>", "»");
        &plain
    } else {
        body
    };
    if !styled(&document, comparison) {
        return None;
    }
    if let Some(marker) = marker {
        if let RichBlock::Paragraph(content) = &mut document.blocks[0].value {
            content.insert(
                0,
                source.located(authored(marker), Inline::Text(marker.to_owned())),
            );
        }
        document.blocks[0].origins = source.located(&source.text, ()).origins;
    }
    Some(document)
}

pub(crate) fn class_member_stars(
    expanded: &ExpandedBlock,
    command: &ExpansionSpan,
    raw: &str,
) -> RichDocument {
    let mut source = LabelSource::new(expanded);
    source.append(raw, command, false);
    // Java consumes each group of five as a bold asterisk and shows the remainder literally.
    let mut chunks = source.text.as_bytes().chunks_exact(5);
    let mut content = Vec::new();
    for (index, _) in chunks.by_ref().enumerate() {
        let start = index * 5;
        content.push(source.located(
            &source.text[start..start + 5],
            Inline::Styled {
                style: TextStyle {
                    bold: Some(true),
                    ..Default::default()
                },
                content: vec![
                    source.located(&source.text[start + 2..start + 3], Inline::Text("*".into())),
                ],
            },
        ));
    }
    let remainder = &source.text[source.text.len() - chunks.remainder().len()..];
    if !remainder.is_empty() {
        content.push(source.located(remainder, Inline::Text(remainder.to_owned())));
    }
    RichDocument {
        blocks: vec![source.located(&source.text, RichBlock::Paragraph(content))],
    }
}

/// Keep the established plain layout for labels that only contain literal runs.
pub(crate) fn styled(document: &RichDocument, raw: &str) -> bool {
    use RichBlock::Paragraph;
    document.plain_text() != raw || document.blocks.iter().any(|block| {
        !matches!(&block.value, Paragraph(content) if content.iter().all(|node| matches!(node.value, Inline::Text(_) | Inline::Break)))
    })
}

struct Parser<'a> {
    input: &'a LabelSource<'a>,
    literal_underline: bool,
    multiline_note: bool,
    member_row: bool,
    member_stereotypes: bool,
}

pub(crate) fn note_lines(text: &str) -> impl Iterator<Item = &str> {
    let indent = |line: &str| {
        line.bytes()
            .take_while(|ch| matches!(ch, b' ' | b'\t'))
            .count()
    };
    let columns = text
        .lines()
        .map(|line| (indent(line), line.len()))
        .filter_map(|(indent, length)| (indent < length).then_some(indent))
        .min()
        .unwrap_or(0);
    text.split('\n')
        .map(move |line| &line[indent(line).min(columns)..])
}

fn document_lines(text: &str, multiline_note: bool) -> impl Iterator<Item = &str> {
    let mut notes = note_lines(if multiline_note { text } else { "" });
    let mut blocks = block_lines(text);
    std::iter::from_fn(move || {
        if multiline_note {
            notes.next()
        } else {
            blocks.next()
        }
    })
}

pub(crate) fn literal_code_ranges(
    text: &str,
    multiline_note: bool,
) -> impl Iterator<Item = Range<usize>> + '_ {
    let base = text.as_ptr() as usize;
    let mut lines = document_lines(text, multiline_note);
    std::iter::from_fn(move || {
        let open = lines.find(|line| line.trim().eq_ignore_ascii_case("<code>"))?;
        let start = open.as_ptr() as usize - base + open.len();
        let end = lines
            .find(|line| line.trim().eq_ignore_ascii_case("</code>"))
            .map_or(text.len(), |close| close.as_ptr() as usize - base);
        Some(start..end)
    })
}

impl Parser<'_> {
    fn document(&self, blocks: bool) -> RichDocument {
        let text = &self.input.text;
        if !blocks {
            return RichDocument {
                blocks: vec![self
                    .input
                    .located(text, RichBlock::Paragraph(self.inlines(text, 0)))],
            };
        }
        let mut lines = document_lines(text, self.multiline_note).peekable();
        let mut output = Vec::new();
        while let Some(line) = lines.next() {
            let trimmed = line.trim();
            let block = if trimmed.eq_ignore_ascii_case("<code>") {
                let mut code = Vec::new();
                for line in lines.by_ref() {
                    if line.trim().eq_ignore_ascii_case("</code>") {
                        break;
                    }
                    code.push(self.input.located(line, line.to_owned()));
                }
                RichBlock::Code(code)
            } else if let Some((kind, title)) = rule(trimmed) {
                RichBlock::Rule {
                    kind,
                    title: self.inlines(title, 0),
                }
            } else if let Some(title) = heading(trimmed) {
                let level = (trimmed.len() - title.len()).min(4);
                let level = trimmed
                    .bytes()
                    .take_while(|&ch| ch == b'=')
                    .count()
                    .min(level);
                let mut content = self.inlines(title, 0);
                if level == 4 {
                    content = vec![self.input.located(
                        trimmed,
                        Inline::Styled {
                            style: TextStyle {
                                bold: Some(false),
                                italic: Some(true),
                                ..TextStyle::default()
                            },
                            content,
                        },
                    )];
                }
                RichBlock::Heading {
                    level: level as u8,
                    content,
                }
            } else if list_line(trimmed).is_some() {
                let mut items = Vec::new();
                let mut counts = Vec::new();
                for (marker, depth, content) in std::iter::once(line)
                    .chain(std::iter::from_fn(|| {
                        lines.next_if(|line| list_line(line.trim()).is_some())
                    }))
                    .filter_map(|line| list_line(line.trim()))
                {
                    counts.truncate(depth);
                    counts.resize(depth, 0);
                    let number = if marker == b'#' {
                        counts[depth - 1] += 1;
                        Some(counts[depth - 1])
                    } else {
                        counts[depth - 1] = 0;
                        None
                    };
                    items.push(ListItem {
                        depth: depth - 1,
                        number,
                        content: self.inlines(content, 0),
                    });
                }
                RichBlock::List(items)
            } else if tree_line(line).is_some() {
                let mut items = Vec::new();
                let mut indents = Vec::new();
                for line in std::iter::once(line).chain(std::iter::from_fn(|| {
                    lines.next_if(|line| tree_line(line).is_some())
                })) {
                    let (indent, content) = tree_line(line).unwrap();
                    while indents.last().is_some_and(|&last| last > indent) {
                        indents.pop();
                    }
                    if indents.last() != Some(&indent) {
                        indents.push(indent);
                    }
                    items.push(TreeItem {
                        depth: indents.len() - 1,
                        content: self.inlines(content, 0),
                    });
                }
                RichBlock::Tree(items)
            } else if table_line(trimmed).is_some() {
                let rows = std::iter::once(line)
                    .chain(std::iter::from_fn(|| {
                        lines.next_if(|line| table_line(line.trim()).is_some())
                    }))
                    .map(|line| self.table_row(line.trim()))
                    .collect();
                RichBlock::Table(rows)
            } else {
                let paragraph = if self.multiline_note {
                    line
                } else {
                    line.trim_start()
                };
                RichBlock::Paragraph(self.inlines(paragraph, 0))
            };
            // Include the complete construct, including all of its rows/items.
            let end = lines.peek().map_or(text.len(), |line| {
                line.as_ptr() as usize - text.as_ptr() as usize
            });
            let start = line.as_ptr() as usize - text.as_ptr() as usize;
            output.push(self.input.located(&text[start..end], block));
        }
        RichDocument { blocks: output }
    }

    fn table_row(&self, line: &str) -> TableRow {
        let (row, colors) = table_line(line).unwrap();
        let mut colors = colors.into_iter();
        let background = colors.next().and_then(rgb);
        let border = match colors.next() {
            Some("transparent") => TableBorder::Hidden,
            Some(color) => rgb(color).map_or(TableBorder::Default, TableBorder::Color),
            None => TableBorder::Default,
        };
        let cells = table_cells(row)
            .map(|cell| {
                let cell_origin = self.input.located(cell, ()).origins;
                let cell = cell.trim_end();
                let header = cell.strip_prefix('=');
                let (cell, colors) = color_prefix(header.unwrap_or(cell));
                let (cell, align) = [
                    ("<r>", TextAlign::Right),
                    ("<c>", TextAlign::Center),
                    ("<l>", TextAlign::Left),
                ]
                .into_iter()
                .find_map(|(tag, align)| {
                    cell.strip_prefix(tag)
                        .map(|cell| (cell.trim_start(), align))
                })
                .unwrap_or((cell, TextAlign::Left));
                TableCell {
                    origins: cell_origin,
                    content: self.inlines(cell.trim(), 0),
                    style: TextStyle {
                        background: colors.first().and_then(|color| rgb(color)),
                        bold: header.map(|_| true),
                        ..TextStyle::default()
                    },
                    align,
                }
            })
            .collect();
        TableRow {
            origins: self.input.located(line, ()).origins,
            cells,
            background,
            border,
        }
    }

    fn inlines(&self, mut input: &str, depth: usize) -> Inlines {
        let mut nodes = Vec::new();
        if depth >= 32 {
            return vec![self.input.located(input, Inline::Text(input.to_owned()))];
        }
        let mut plain = input;
        let mut plain_len = 0;
        while !input.is_empty() {
            let preceded_by_colon = plain[..plain_len].ends_with(':');
            let grapheme = if input.as_bytes()[0].is_ascii() {
                &input[..1]
            } else {
                input.graphemes(true).next().unwrap()
            };
            if let Some((length, value)) = self
                .token(input, depth, preceded_by_colon)
                .or_else(|| literal_glyph(grapheme).map(|value| (grapheme.len(), value)))
            {
                if plain_len != 0 {
                    let text = &plain[..plain_len];
                    nodes.push(self.input.located(text, Inline::Text(text.to_owned())));
                }
                nodes.push(self.input.located(&input[..length], value));
                input = &input[length..];
                plain = input;
                plain_len = 0;
            } else {
                let length = grapheme.len();
                plain_len += length;
                input = &input[length..];
            }
        }
        if plain_len != 0 {
            nodes.push(self.input.located(plain, Inline::Text(plain.to_owned())));
        }
        nodes
    }

    fn token(&self, input: &str, depth: usize, preceded_by_colon: bool) -> Option<(usize, Inline)> {
        if self.member_row && input.starts_with(r"\\") {
            return Some((2, Inline::Text("\\".to_owned())));
        }
        if self.member_stereotypes {
            if let Some((role, _)) = input
                .strip_prefix("<<")
                .and_then(|text| text.split_once(">>"))
            {
                return Some((role.len() + 4, Inline::Text(format!("«{}»", role.trim()))));
            }
        }
        if let Some(token) = [r"\n", "<br/>", "<br>", "\n"].into_iter().find(|&token| {
            (token != r"\n" || !self.multiline_note)
                && (!self.member_row || !token.starts_with('<'))
                && input.starts_with(token)
        }) {
            return Some((token.len(), Inline::Break));
        }
        if let Some(escaped) = input.strip_prefix('~') {
            if escaped.starts_with(['*', '/', '_', '-', '"', '[', '<', '#']) {
                return Some((2, Inline::Text(escaped[..1].to_owned())));
            }
        }
        if let Some(link) = link_body(input) {
            if let Some((target, tooltip, label)) = link_parts(link.trim()) {
                return Some((
                    link.len() + 4,
                    Inline::Link {
                        target: target.to_owned(),
                        tooltip: tooltip.map(str::to_owned),
                        // The pinned implementation uses link labels literally.
                        content: self.literal_runs(label),
                    },
                ));
            }
        }
        for (marker, prop) in [
            ("**", "b"),
            ("//", "i"),
            ("__", "u"),
            ("--", "s"),
            ("~~", "w"),
            ("\"\"", "font"),
        ] {
            if marker == "//" && preceded_by_colon {
                continue;
            }
            if marker == "__" && self.literal_underline {
                continue;
            }
            if let Some(after) = input.strip_prefix(marker) {
                if let Some(close) = closing_marker(after, marker).filter(|&close| close > 0) {
                    let body = &after[..close];
                    return Some((
                        2 * marker.len() + close,
                        Inline::Styled {
                            style: style(prop, (prop == "font").then_some("monospaced")).unwrap(),
                            content: self.inlines(body, depth + 1),
                        },
                    ));
                }
            }
        }
        if let Some((body, rest)) = tag_body(input) {
            let tag_len = input.len() - rest.len();
            if let Some(ch) = body.strip_prefix("U+").and_then(codepoint) {
                return Some((tag_len, Inline::Text(ch.to_string())));
            }
            if let Some(asset) = asset(body) {
                return Some((tag_len, asset));
            }
            if let Some(image) = body
                .strip_prefix("img:")
                .or_else(|| body.strip_prefix("img "))
            {
                return image_asset(image).map(|asset| (tag_len, Inline::Asset(asset)));
            }
            let body = body.trim_end();
            let (name, argument) = body
                .split_once(':')
                .filter(|(name, _)| !name.contains(char::is_whitespace))
                .or_else(|| {
                    body.split_once(char::is_whitespace)
                        .filter(|(name, _)| matches!(*name, "font" | "color"))
                })
                .map_or((body, None), |(name, arg)| (name, Some(arg)));
            let name = name.to_ascii_lowercase();
            let argument = argument.map(str::trim);
            let format = if name == "font"
                && body.starts_with("font ")
                && argument.is_some_and(|arg| arg.contains('='))
            {
                font_attributes(argument?)
            } else {
                style(&name, argument)
            };
            if let Some(style) = format {
                if self.member_row && rest.is_empty() {
                    return None;
                }
                let close =
                    closing_tag(rest, &name).filter(|&(start, _)| !self.member_row || start != 0);
                let contents = &rest[..close.map_or(rest.len(), |(start, _)| start)];
                let consumed = close.map_or(input.len(), |(_, end)| tag_len + end);
                return Some((
                    consumed,
                    Inline::Styled {
                        style,
                        content: self.inlines(contents, depth + 1),
                    },
                ));
            }
        }
        if let Some((decimal, _)) = input.strip_prefix("&#").and_then(|s| s.split_once(';')) {
            if let Some(ch) = decimal.parse().ok().and_then(char::from_u32) {
                return Some((decimal.len() + 3, Inline::Text(ch.to_string())));
            }
        }
        None
    }

    fn literal_runs(&self, input: &str) -> Inlines {
        let mut nodes = Vec::new();
        let mut plain = 0;
        for (start, grapheme) in input.grapheme_indices(true) {
            if let Some(glyph) = literal_glyph(grapheme) {
                if plain < start {
                    let text = &input[plain..start];
                    nodes.push(self.input.located(text, Inline::Text(text.to_owned())));
                }
                nodes.push(self.input.located(grapheme, glyph));
                plain = start + grapheme.len();
            }
        }
        if plain < input.len() {
            let text = &input[plain..];
            nodes.push(self.input.located(text, Inline::Text(text.to_owned())));
        }
        nodes
    }
}

fn literal_glyph(grapheme: &str) -> Option<Inline> {
    let mut chars = grapheme.chars();
    let ch = chars.next()?;
    let prefer_image = match (chars.next(), chars.next()) {
        (None, None) => false,
        (Some('\u{fe0f}'), None) => true,
        _ => return None,
    };
    let fallback = crate::icons::literal_emoji(ch)?;
    Some(Inline::Glyph {
        text: grapheme.to_owned(),
        fallback,
        prefer_image,
    })
}
pub(crate) fn link_parts(text: &str) -> Option<(&str, Option<&str>, &str)> {
    let (target, rest) = if let Some(quoted) = text.strip_prefix('"') {
        quoted.split_once('"')?
    } else {
        let end = text
            .find(|ch: char| ch.is_whitespace() || ch == '{')
            .unwrap_or(text.len());
        text.split_at(end)
    };
    let rest = rest.trim_start();
    let (tooltip, label) = if let Some(tooltip) = rest.strip_prefix('{') {
        let (tooltip, label) = tooltip.split_once('}')?;
        (Some(tooltip), label.trim_start())
    } else {
        (None, rest)
    };
    let label = if label.is_empty() {
        if target.is_empty() {
            tooltip?
        } else {
            target
        }
    } else {
        label
    };
    (!label.contains(['[', ']'])).then_some((target, tooltip, label))
}

fn tag_body(input: &str) -> Option<(&str, &str)> {
    let tail = input.strip_prefix('<')?;
    let end = tail.find(['<', '>'])?;
    tail[end..]
        .strip_prefix('>')
        .map(|rest| (&tail[..end], rest))
}

pub(crate) fn link_body(input: &str) -> Option<&str> {
    let tail = input.strip_prefix("[[")?;
    let end = tail.find(['[', ']'])?;
    tail[end..].starts_with("]]").then_some(&tail[..end])
}

fn block_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut physical_lines = text.split_terminator('\n');
    let mut logical_lines = "".split(r"\n");
    logical_lines.next();
    let mut literal = false;
    std::iter::from_fn(move || loop {
        if let Some(line) = logical_lines.next() {
            return Some(line);
        }
        let physical = physical_lines.next()?;
        let marker = physical.trim();
        if marker.eq_ignore_ascii_case("<code>") {
            literal = true;
            return Some(physical);
        }
        if literal {
            literal = !marker.eq_ignore_ascii_case("</code>");
            return Some(physical);
        }
        if table_line(marker).is_some() {
            return Some(physical);
        }
        logical_lines = physical.split(r"\n");
    })
}

fn heading(line: &str) -> Option<&str> {
    let count = line.bytes().take_while(|&ch| ch == b'=').count();
    (1..=4)
        .contains(&count)
        .then(|| line[count..].trim_start())
        .filter(|s| !s.is_empty())
}

fn rule(line: &str) -> Option<(RuleKind, &str)> {
    for (marker, kind) in [
        ("--", RuleKind::Single),
        ("==", RuleKind::Double),
        ("__", RuleKind::Heavy),
        ("..", RuleKind::Dotted),
    ] {
        if let Some(title) = line
            .strip_prefix(marker)
            .and_then(|s| s.strip_suffix(marker))
        {
            let title = title.trim();
            return Some((kind, title));
        }
    }
    None
}

fn list_line(line: &str) -> Option<(u8, usize, &str)> {
    let marker = *line.as_bytes().first()?;
    if !matches!(marker, b'*' | b'#') {
        return None;
    }
    let depth = line.bytes().take_while(|&ch| ch == marker).count();
    let content = &line[depth..];
    if content.is_empty()
        || marker == b'*'
            && depth == 2
            && !content.starts_with(char::is_whitespace)
            && closing_marker(content, "**").is_some()
    {
        return None;
    }
    Some((marker, depth.min(32), content.trim_start()))
}

fn tree_line(line: &str) -> Option<(usize, &str)> {
    let content = line.trim_start();
    Some((
        line.len() - content.len(),
        content.strip_prefix("|_")?.trim_start(),
    ))
}

fn table_line(line: &str) -> Option<(&str, Vec<&str>)> {
    let (line, colors) = color_prefix(line);
    if line.starts_with("|_") {
        return None;
    }
    Some((line.strip_prefix('|')?.strip_suffix('|')?, colors))
}

fn table_cells(row: &str) -> impl Iterator<Item = &str> {
    let mut tail = Some(row);
    std::iter::from_fn(move || {
        let row = tail.take()?;
        let mut index = 0;
        while index < row.len() {
            let value = &row[index..];
            if let Some(link) = link_body(value) {
                index += link.len() + 4;
            } else if let Some((_, rest)) = tag_body(value) {
                index += value.len() - rest.len();
            } else if value.starts_with("~|") {
                index += 2;
            } else if value.starts_with('|') {
                tail = Some(&row[index + 1..]);
                return Some(&row[..index]);
            } else {
                index += value.chars().next().unwrap().len_utf8();
            }
        }
        Some(row)
    })
}

fn color_prefix(line: &str) -> (&str, Vec<&str>) {
    if let Some((colors, tail)) = line.strip_prefix("<#").and_then(|s| s.split_once('>')) {
        (
            tail.trim_start(),
            colors.split(',').map(str::trim).collect(),
        )
    } else {
        (line, Vec::new())
    }
}

fn closing_marker(text: &str, marker: &str) -> Option<usize> {
    text.match_indices(marker).find_map(|(index, _)| {
        let prefix = &text[..index];
        (!prefix.ends_with('~') && (marker != "//" || !prefix.ends_with(':'))).then_some(index)
    })
}

fn closing_tag(text: &str, name: &str) -> Option<(usize, usize)> {
    for (start, _) in text.match_indices('<') {
        if text[..start].ends_with('~') {
            continue;
        }
        let Some((tag, remainder)) = tag_body(&text[start..]) else {
            continue;
        };
        let end = text.len() - remainder.len();
        if tag
            .strip_prefix('/')
            .is_some_and(|tag| tag.eq_ignore_ascii_case(name))
        {
            return Some((start, end));
        }
    }
    None
}

fn style(name: &str, arg: Option<&str>) -> Option<TextStyle> {
    let mut style = TextStyle::default();
    let decoration = arg.and_then(rgb).map_or(Decoration::Ink, Decoration::Color);
    match name {
        "b" => style.bold = Some(true),
        "i" => style.italic = Some(true),
        "u" => style.underline = Some(decoration),
        "s" => style.strike = Some(decoration),
        "w" => style.wave = Some(decoration),
        "plain" => style.reset = true,
        "color" => {
            let (color, opacity) = ink_color(arg?)?;
            style.foreground = Some(color);
            style.foreground_opacity = opacity;
        }
        "back" => style.background = Some(rgb(arg?)?),
        "size" => style.size = Some(arg?.parse::<u16>().ok()?.min(512).into()),
        "font" => style.font = Some(arg?.to_owned()),
        "sub" => style.baseline = Some(Baseline::Subscript),
        "sup" => style.baseline = Some(Baseline::Superscript),
        _ => return None,
    }
    Some(style)
}

fn codepoint(value: &str) -> Option<char> {
    (value.len() <= 6)
        .then(|| u32::from_str_radix(value, 16).ok())
        .flatten()
        .and_then(char::from_u32)
}

fn scale(value: &str) -> Option<f64> {
    value
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.0 && *n <= 32.0)
}

fn font_attributes(input: &str) -> Option<TextStyle> {
    let mut format = TextStyle::default();
    let mut remaining = input;
    while !remaining.trim().is_empty() {
        let ((key, value), rest) = attribute(remaining)?;
        remaining = rest;
        match key {
            "size" => format.size = style("size", Some(value))?.size,
            "color" => {
                let (color, opacity) = ink_color(value)?;
                // The HTML-style attribute inherits the current ink for
                // eight-digit hex. The Creole color tag consumes that form.
                if opacity.is_none() || value.eq_ignore_ascii_case("transparent") {
                    format.foreground = Some(color);
                    format.foreground_opacity = opacity;
                }
            }
            "face" => format.font = Some(value.to_owned()),
            _ => return None,
        }
    }
    Some(format)
}

fn attribute(input: &str) -> Option<((&str, &str), &str)> {
    let input = input.trim_start();
    let key_end = input.find(|ch: char| ch == '=' || ch.is_whitespace())?;
    let key = &input[..key_end];
    if key.is_empty()
        || !key
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
    {
        return None;
    }
    let value = input[key_end..]
        .trim_start()
        .strip_prefix('=')?
        .trim_start();
    let (value, rest) = if let Some(quoted) = value
        .strip_prefix('"')
        .map(|s| (s, '"'))
        .or_else(|| value.strip_prefix('\'').map(|s| (s, '\'')))
    {
        quoted.0.split_once(quoted.1)?
    } else {
        value.split_at(value.find(char::is_whitespace).unwrap_or(value.len()))
    };
    (!value.is_empty() && (rest.is_empty() || rest.starts_with(char::is_whitespace)))
        .then_some(((key, value), rest))
}

fn asset(body: &str) -> Option<Inline> {
    let key_start = body.find(['&', ':', '$'])?;
    let (prefix, token) = body.split_at(key_start);
    if !prefix.is_empty() && !prefix.starts_with('#') {
        return None;
    }
    let marker = token.as_bytes()[0];
    let input = &token[1..];
    let (name, suffix) = if marker == b':' {
        input.split_once(':')?
    } else {
        let end = input
            .find(|ch: char| !ch.is_ascii_alphanumeric() && !matches!(ch, '_' | '-' | '.'))
            .unwrap_or(input.len());
        (&input[..end], &input[end..])
    };
    if !crate::sprites::valid_name(name) {
        return None;
    }
    let mut scale_factor = 1.0;
    let mut recolor = None;
    for option in suffix
        .trim_matches(['{', '}'])
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some(value) = option
            .strip_prefix('*')
            .or_else(|| option.strip_prefix("scale="))
        {
            scale_factor = scale(value)?;
        } else if let Some(color) = option
            .strip_prefix("color=")
            .or_else(|| option.strip_prefix("color:"))
        {
            recolor = Some(color.trim());
        } else {
            return None;
        }
    }
    let recolor = (!prefix.is_empty()).then_some(prefix).or(recolor);
    let color = recolor.and_then(rgb);
    if marker == b'$' {
        return Some(Inline::Asset(TextAsset::Sprite {
            name: name.to_owned(),
            scale: scale_factor,
            color,
        }));
    }
    let (key, default_scale) = if marker == b'&' {
        ("i:", 8.0 / 32.0)
    } else {
        ("e:", 16.0 / 32.0)
    };
    let tint = if recolor.is_some_and(|s| matches!(s, "0" | "#0")) {
        IconTint::Grayscale
    } else if let Some(color) = color {
        IconTint::Color(color)
    } else if marker == b'&' {
        IconTint::Ink
    } else {
        IconTint::Original
    };
    let lookup = format!("{key}{}", name.to_ascii_lowercase());
    let missing = if marker == b'&' {
        Inline::Text(String::new())
    } else {
        Inline::Styled {
            style: TextStyle {
                foreground: Some([255, 0, 0]),
                ..TextStyle::default()
            },
            content: vec![Located::generated(Inline::Text(format!("¿{name}?")))],
        }
    };
    Some(crate::icons::load(&lookup).map_or(missing, |image| {
        Inline::Asset(TextAsset::Icon {
            name: name.to_owned(),
            image,
            scale: scale_factor * default_scale,
            tint,
        })
    }))
}

fn image_asset(input: &str) -> Option<TextAsset> {
    let input = input.trim();
    let (input, suffix_scale) = if let Some((target, factor)) = input.split_once("{scale=") {
        (target.trim_end(), Some(scale(factor.strip_suffix('}')?)?))
    } else {
        (input, None)
    };
    let mut placement = ImagePlacement::default();
    let (target, factor) = if input
        .split(|ch: char| ch == '=' || ch.is_whitespace())
        .next()
        .is_some_and(|key| ["src", "valign", "vspace"].contains(&key))
    {
        let mut remaining = input
            .strip_suffix('/')
            .filter(|text| {
                text.ends_with(|ch: char| ch.is_whitespace() || matches!(ch, '"' | '\''))
            })
            .unwrap_or(input);
        let mut target = None;
        let mut factor = None;
        while !remaining.trim().is_empty() {
            let ((key, value), rest) = attribute(remaining)?;
            remaining = rest;
            match key {
                "src" => target = Some(value),
                "scale" => factor = Some(scale(value)?),
                "vspace" => placement.vertical_padding = value.parse::<u16>().ok()?.min(512),
                "valign" => {
                    placement.alignment = match value {
                        "top" => ImageAlignment::Top,
                        "middle" => ImageAlignment::Middle,
                        "bottom" => ImageAlignment::Bottom,
                        _ => return None,
                    };
                }
                _ => {}
            }
        }
        (target?, factor.unwrap_or(1.0))
    } else {
        let (target, factor) = if let Some((target, factor)) = input.rsplit_once(" scale=") {
            (target.trim_end(), scale(factor)?)
        } else {
            (input, 1.0)
        };
        let target = match target.chars().next()? {
            quote @ ('"' | '\'') => target[1..].strip_suffix(quote)?,
            _ => target,
        };
        (target, factor)
    };
    (!target.is_empty()).then(|| TextAsset::Image {
        target: target.to_owned(),
        snapshot: None,
        scale: suffix_scale.unwrap_or(factor),
        placement,
    })
}
