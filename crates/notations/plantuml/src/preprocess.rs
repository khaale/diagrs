use std::{collections::HashMap, ops::Range, path::Path};

use diagrs_core::{
    Diagnostic, DiagnosticKind, ExpandedText, ExpansionSpan, Invocation, Origin, SourceFile,
    SourceSpan,
};

use crate::document::{lines, AuthoredBlock, Document};

/// Supplies the snapshot for a relative include. The including file is the base for resolution.
pub trait IncludeResolver: Send + Sync {
    fn resolve(&self, including: &Path, relative: &Path) -> Option<SourceFile>;
}

impl<F> IncludeResolver for F
where
    F: Fn(&Path, &Path) -> Option<SourceFile> + Send + Sync,
{
    fn resolve(&self, including: &Path, relative: &Path) -> Option<SourceFile> {
        self(including, relative)
    }
}

pub struct ExpandedBlock {
    pub(crate) source: SourceSpan,
    pub(crate) text: ExpandedText,
    files: Vec<SourceFile>,
    map: Vec<OriginEntry>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

pub struct OriginEntry {
    pub expanded: ExpansionSpan,
    pub origin: Origin,
    pub(crate) diagnostic: Option<Diagnostic>,
}

impl ExpandedBlock {
    pub fn source(&self) -> &SourceSpan {
        &self.source
    }

    pub fn text(&self) -> &ExpandedText {
        &self.text
    }

    pub fn diagnostics(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().chain(
            self.map
                .iter()
                .filter_map(|entry| entry.diagnostic.as_ref()),
        )
    }

    /// The main source followed by the resolved include snapshots used for this block.
    pub fn files(&self) -> &[SourceFile] {
        &self.files
    }

    pub fn origin_map(&self) -> &[OriginEntry] {
        &self.map
    }

    /// Looks up the origin for a span contained within one expanded command.
    pub fn origin(&self, span: &ExpansionSpan) -> Option<&Origin> {
        self.text.slice(span)?;
        let bytes = span.bytes();
        let index = self
            .map
            .partition_point(|entry| entry.expanded.bytes().end < bytes.end);
        let entry = self.map.get(index)?;
        (entry.expanded.bytes().start <= bytes.start).then_some(&entry.origin)
    }

    pub fn authored_slice(&self, span: &SourceSpan) -> Option<&str> {
        self.files.iter().find_map(|file| file.slice(span))
    }
}

impl Document {
    pub fn expand(&self, index: usize, resolver: &dyn IncludeResolver) -> Option<ExpandedBlock> {
        let block = self.blocks.get(index)?;
        Some(Expander::new(&self.source, resolver).expand(&self.source, block))
    }
}

#[derive(Clone)]
struct BodyLine {
    text: String,
    origin: Origin,
}

struct Procedure {
    parameters: Vec<String>,
    body: Vec<BodyLine>,
}

struct Expander<'a> {
    resolver: &'a dyn IncludeResolver,
    files: Vec<SourceFile>,
    procedures: HashMap<String, Procedure>,
    text: String,
    entries: Vec<(Range<usize>, Origin, Option<Diagnostic>)>,
    calls: usize,
}

const MAX_DEPTH: usize = 32;
const MAX_CALLS: usize = 10_000;

impl<'a> Expander<'a> {
    fn new(source: &SourceFile, resolver: &'a dyn IncludeResolver) -> Self {
        Self {
            resolver,
            files: vec![source.clone()],
            procedures: HashMap::new(),
            text: String::new(),
            entries: Vec::new(),
            calls: 0,
        }
    }

    fn expand(mut self, source: &SourceFile, block: &AuthoredBlock) -> ExpandedBlock {
        self.expand_file(source, block.body.clone(), &[]);
        let text = ExpandedText::new(self.text);
        let map = self
            .entries
            .into_iter()
            .map(|(bytes, origin, diagnostic)| OriginEntry {
                expanded: text.span(bytes).unwrap(),
                origin,
                diagnostic,
            })
            .collect();
        ExpandedBlock {
            source: block.span.clone(),
            text,
            files: self.files,
            map,
            diagnostics: block.diagnostics.clone(),
        }
    }

    fn expand_file(&mut self, source: &SourceFile, span: SourceSpan, includes: &[SourceSpan]) {
        let input = lines(source, span).map(|(text, span, _)| {
            let mut origin = Origin::direct(span);
            origin.includes = includes.to_vec();
            BodyLine {
                text: text.to_owned(),
                origin,
            }
        });
        self.expand_lines(input);
    }

    fn expand_lines(&mut self, mut input: impl Iterator<Item = BodyLine>) {
        while let Some(line) = input.next() {
            let keyword = directive(&line.text);
            if keyword == "!procedure" {
                let mut body = Vec::new();
                let mut closed = false;
                for item in input.by_ref() {
                    if item.text == "!endprocedure" {
                        closed = true;
                        break;
                    }
                    body.push(item);
                }
                self.define(line, body, closed);
            } else if let Some(end) = compound_end(keyword) {
                let mut ends = vec![end];
                for item in input.by_ref() {
                    let keyword = directive(&item.text);
                    if ends.last() == Some(&keyword) {
                        ends.pop();
                        if ends.is_empty() {
                            break;
                        }
                    } else if let Some(end) = compound_end(keyword) {
                        ends.push(end);
                    }
                }
                self.problem(
                    line,
                    DiagnosticKind::Unsupported,
                    "Unsupported preprocessor block",
                );
            } else {
                self.expand_line(line);
            }
        }
    }

    fn define(&mut self, line: BodyLine, body: Vec<BodyLine>, closed: bool) {
        if !closed {
            self.problem(line, DiagnosticKind::Syntax, "Missing !endprocedure");
            return;
        }
        let signature = line.text["!procedure".len()..].trim();
        if let Some((name, parameters)) = call(signature) {
            if parameters.iter().all(|arg| variable(arg))
                && !parameters
                    .iter()
                    .enumerate()
                    .any(|(i, arg)| parameters[..i].contains(arg))
            {
                self.procedures.insert(
                    name.to_owned(),
                    Procedure {
                        parameters: parameters.into_iter().map(str::to_owned).collect(),
                        body,
                    },
                );
                return;
            }
        }
        self.problem(
            line,
            DiagnosticKind::Unsupported,
            "Unsupported procedure signature",
        );
    }

    fn expand_line(&mut self, line: BodyLine) {
        match directive(&line.text) {
            "!include" => self.include(line),
            "!pragma" => {
                if has_expression(&line.text) {
                    self.problem(
                        line,
                        DiagnosticKind::Unsupported,
                        "Unsupported preprocessor expression",
                    );
                } else {
                    self.emit(line, None);
                }
            }
            "!endprocedure" => {
                self.problem(line, DiagnosticKind::Syntax, "Unexpected !endprocedure")
            }
            _ if line.text.starts_with('!') => {
                self.problem(
                    line,
                    DiagnosticKind::Unsupported,
                    "Unsupported preprocessor directive",
                );
            }
            _ if line.text.starts_with('$') && line.text.contains('(') => self.invoke(line),
            _ if has_expression(&line.text) => {
                self.problem(
                    line,
                    DiagnosticKind::Unsupported,
                    "Unsupported preprocessor expression",
                );
            }
            _ => self.emit(line, None),
        }
    }

    fn include(&mut self, line: BodyLine) {
        let name = line.text["!include".len()..].trim();
        let quoted = name
            .strip_prefix('"')
            .and_then(|name| name.strip_suffix('"'));
        let relative = Path::new(quoted.unwrap_or(name));
        if relative.as_os_str().is_empty() {
            self.problem(line, DiagnosticKind::Syntax, "Expected an include path");
            return;
        }
        if relative.is_absolute()
            || name.starts_with('<')
            || name.contains("://")
            || (quoted.is_none() && name.contains(char::is_whitespace))
            || name.contains('!')
        {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Expected a local relative include",
            );
            return;
        }
        if !line.origin.invocations.is_empty() {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Include inside a procedure",
            );
            return;
        }
        let caller = line.origin.authored.path();
        let resolved = self.resolver.resolve(caller, relative);
        if let Some(file) = resolved {
            let mut chain = line.origin.includes.clone();
            chain.push(line.origin.authored.clone());
            if chain.len() >= MAX_DEPTH || chain.iter().any(|span| span.path() == file.path()) {
                self.problem(
                    line,
                    DiagnosticKind::Include,
                    "Recursive or excessively nested include",
                );
                return;
            }
            self.files.push(file.clone());
            self.expand_file(&file, file.full_span(), &chain);
        } else {
            let message = format!("Could not resolve include '{}'", relative.display());
            self.problem(line, DiagnosticKind::Include, message);
        }
    }

    fn invoke(&mut self, line: BodyLine) {
        let Some((name, arguments)) = call(&line.text) else {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Unsupported procedure invocation",
            );
            return;
        };
        if !arguments.iter().all(|arg| literal(arg)) {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Expected literal procedure arguments",
            );
            return;
        }
        let Some(procedure) = self.procedures.get(name) else {
            self.problem(line, DiagnosticKind::Unrecognized, "Unknown procedure");
            return;
        };
        if procedure.parameters.len() != arguments.len()
            || line.origin.invocations.len() >= MAX_DEPTH
        {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Unsupported procedure arity or nesting",
            );
            return;
        }
        if self.calls >= MAX_CALLS {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Procedure expansion limit reached",
            );
            return;
        }
        self.calls += 1;
        let values: HashMap<_, _> = procedure
            .parameters
            .iter()
            .map(String::as_str)
            .zip(arguments.into_iter().map(|arg| {
                arg.strip_prefix('"')
                    .and_then(|arg| arg.strip_suffix('"'))
                    .unwrap_or(arg)
            }))
            .collect();
        let expanded: Vec<_> = procedure
            .body
            .iter()
            .map(|item| {
                let mut origin = item.origin.clone();
                origin.invocations = line.origin.invocations.clone();
                origin.invocations.push(Invocation {
                    site: line.origin.authored.clone(),
                    definition: origin.authored.clone(),
                    includes: line.origin.includes.clone(),
                });
                BodyLine {
                    text: substitute(&item.text, &values),
                    origin,
                }
            })
            .collect();
        self.expand_lines(expanded.into_iter());
    }

    fn problem(&mut self, line: BodyLine, kind: DiagnosticKind, message: impl Into<String>) {
        let diagnostic = Diagnostic::located(kind, message, line.origin.location().clone());
        self.emit(line, Some(diagnostic));
    }

    fn emit(&mut self, line: BodyLine, diagnostic: Option<Diagnostic>) {
        let start = self.text.len();
        self.text.push_str(&line.text);
        self.entries
            .push((start..self.text.len(), line.origin, diagnostic));
        self.text.push('\n');
    }
}

fn directive(line: &str) -> &str {
    line.split(|ch: char| ch.is_whitespace() || ch == '(')
        .next()
        .unwrap_or_default()
}

fn compound_end(directive: &str) -> Option<&'static str> {
    match directive {
        "!if" | "!ifdef" | "!ifndef" => Some("!endif"),
        "!while" => Some("!endwhile"),
        "!foreach" => Some("!endfor"),
        "!function" => Some("!endfunction"),
        "!definelong" => Some("!enddefinelong"),
        "!startsub" => Some("!endsub"),
        _ => None,
    }
}

fn variable(word: &str) -> bool {
    word.strip_prefix('$').is_some_and(|name| {
        !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
    })
}

/// Parses the supported subset of TIM calls with literal arguments.
fn call(line: &str) -> Option<(&str, Vec<&str>)> {
    let (name, args) = line.split_once('(')?;
    let args = args.strip_suffix(')')?;
    if !variable(name) {
        return None;
    }
    let mut arguments = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    for (offset, ch) in args.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                arguments.push(args[start..offset].trim());
                start = offset + 1;
            }
            '(' | ')' | '=' if !quoted => return None,
            _ => {}
        }
    }
    if !args.trim().is_empty() {
        arguments.push(args[start..].trim());
    }
    (!quoted && arguments.iter().all(|arg| !arg.is_empty())).then_some((name, arguments))
}

fn literal(arg: &str) -> bool {
    if let Some(quoted) = arg.strip_prefix('"').and_then(|arg| arg.strip_suffix('"')) {
        return !quoted.contains(['"', '\\']) && !has_expression(quoted);
    }
    let mut chars = arg.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
        || arg
            .parse::<i64>()
            .is_ok_and(|value| value.to_string() == arg)
}

fn has_expression(text: &str) -> bool {
    text.match_indices(['$', '%']).any(|(offset, sigil)| {
        let tail = &text[offset + 1..];
        if !tail.starts_with(|ch: char| ch.is_alphabetic() || ch == '_') {
            return false;
        }
        sigil == "$"
            || tail
                .trim_start_matches(|ch: char| ch.is_alphanumeric() || ch == '_')
                .starts_with('(')
    })
}

fn substitute(text: &str, values: &HashMap<&str, &str>) -> String {
    let mut output = String::new();
    let mut remaining = text;
    while let Some(offset) = remaining.find('$') {
        output.push_str(&remaining[..offset]);
        let tail = &remaining[offset + 1..];
        let name_length = tail
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap_or(tail.len());
        let token = &remaining[offset..offset + name_length + 1];
        output.push_str(values.get(token).copied().unwrap_or(token));
        remaining = &tail[name_length..];
    }
    output.push_str(remaining);
    output
}
