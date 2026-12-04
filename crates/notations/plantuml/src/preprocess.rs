#[path = "include_selection.rs"]
mod include_selection;
#[path = "tim_runtime.rs"]
mod tim_runtime;

#[path = "legacy_defines.rs"]
mod legacy_defines;

use crate::tim_expression::{self, variable, Argument, Expr, Value};
use include_selection::{Selection, SelectionKey};
use url::Url;

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    path::{Path, PathBuf},
    rc::Rc,
};

use diagrs_core::{
    Diagnostic, DiagnosticKind, ExpandedText, ExpansionSpan, Invocation, Origin, SourceFile,
    SourceSpan,
};

use crate::document::{expansion_lines, java_trim_space, project, AuthoredBlock, Document};

use crate::input::{
    ExpansionLimits, IncludeResolver, InputOptions, InputPermissions, LocalIncludeSelection,
    ResourceRequest, ResourceTarget, UrlResourceError,
};

pub struct ExpandedBlock {
    pub(crate) layout_comments: crate::layout_directives::Comments,
    pub(crate) creole: bool,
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
    pub(crate) jaws_payload: bool,
    fragments: Vec<Range<usize>>,
}

impl OriginEntry {
    fn projected_ranges(
        &self,
        bytes: Range<usize>,
        unchanged: bool,
    ) -> impl Iterator<Item = Range<usize>> + '_ {
        let authored = self.origin.authored.bytes();
        let start = authored.start;
        let contiguous = self.fragments.is_empty().then(|| {
            if unchanged {
                start + bytes.start..start + bytes.end
            } else {
                authored
            }
        });
        contiguous.into_iter().chain(
            project(&self.fragments, bytes).map(move |part| start + part.start..start + part.end),
        )
    }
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
        Some(&self.origin_entry(span)?.origin)
    }

    fn origin_entry(&self, span: &ExpansionSpan) -> Option<&OriginEntry> {
        self.text.slice(span)?;
        let bytes = span.bytes();
        let index = self
            .map
            .partition_point(|entry| entry.expanded.bytes().end < bytes.end);
        let entry = self.map.get(index)?;
        (entry.expanded.bytes().start <= bytes.start).then_some(entry)
    }

    pub fn authored_slice(&self, span: &SourceSpan) -> Option<&str> {
        self.files.iter().find_map(|file| file.slice(span))
    }

    /// Returns the authored byte ranges contributing to a span within one command.
    /// Generated text without a byte-for-byte mapping retains its authored envelope.
    pub fn authored_fragments(&self, span: &ExpansionSpan) -> Option<Vec<SourceSpan>> {
        let entry = self.origin_entry(span)?;
        let start = entry.expanded.bytes().start;
        let (file, unchanged) = self.projection_source(entry);
        Some(
            entry
                .projected_ranges(
                    span.bytes().start - start..span.bytes().end - start,
                    unchanged,
                )
                .map(|range| file.span(range).unwrap())
                .collect(),
        )
    }

    pub(crate) fn exact_authored_span(&self, span: &ExpansionSpan) -> Option<SourceSpan> {
        let entry = self.origin_entry(span)?;
        let (file, unchanged) = self.projection_source(entry);
        if !unchanged && entry.fragments.is_empty() {
            return None;
        }
        let start = entry.expanded.bytes().start;
        let bytes = span.bytes();
        let mut ranges = entry.projected_ranges(bytes.start - start..bytes.end - start, unchanged);
        let range = ranges.next()?;
        if ranges.next().is_some() {
            return None;
        }
        file.span(range)
    }

    pub(crate) fn is_jaws_payload(&self, span: &ExpansionSpan) -> bool {
        self.origin_entry(span)
            .is_some_and(|entry| entry.jaws_payload)
    }

    fn projection_source(&self, entry: &OriginEntry) -> (&SourceFile, bool) {
        let authored = &entry.origin.authored;
        self.files
            .iter()
            .find_map(|file| {
                let raw = file.slice(authored)?;
                Some((file, self.text.slice(&entry.expanded) == Some(raw)))
            })
            .expect("authored command snapshot")
    }

    /// Narrows a subcommand origin to the envelope of its contributing fragments.
    pub(crate) fn subcommand_origins(
        &self,
        span: &ExpansionSpan,
    ) -> impl Fn(Range<usize>) -> Origin + '_ {
        let entry = self.origin_entry(span).expect("expanded command origin");
        let offset = span.bytes().start - entry.expanded.bytes().start;
        let (file, unchanged) = self.projection_source(entry);
        move |bytes| {
            let mut origin = entry.origin.clone();
            let mut fragments =
                entry.projected_ranges(offset + bytes.start..offset + bytes.end, unchanged);
            if let Some(first) = fragments.next() {
                let end = fragments.last().map_or(first.end, |last| last.end);
                origin.authored = file.span(first.start..end).unwrap();
            }
            origin
        }
    }
}

impl Document {
    /// Expands a UML or Creole block with restrictive defaults.
    /// Files and JSON blocks are analyzed directly from the authored body.
    pub fn expand(&self, index: usize, resolver: &dyn IncludeResolver) -> Option<ExpandedBlock> {
        self.expand_with_options(index, resolver, InputOptions::default())
    }

    pub fn expand_with_options(
        &self,
        index: usize,
        resolver: &dyn IncludeResolver,
        options: InputOptions,
    ) -> Option<ExpandedBlock> {
        self.expand_with_local_include_selection(
            index,
            resolver,
            options,
            LocalIncludeSelection::Documented,
        )
    }

    /// Expand with the same local include behavior as a configured frontend.
    pub fn expand_with_local_include_selection(
        &self,
        index: usize,
        resolver: &dyn IncludeResolver,
        options: InputOptions,
        selection: LocalIncludeSelection,
    ) -> Option<ExpandedBlock> {
        let block = self
            .blocks
            .get(index)
            .filter(|block| !block.dialect.is_data())?;
        let mut budget = Budget::new(options.limits);
        Some(
            Expander::new(
                &self.source,
                resolver,
                options.permissions,
                selection,
                &mut budget,
            )
            .expand(&self.source, block),
        )
    }

    pub(crate) fn analyze_blocks<'a>(
        &'a self,
        resolver: &'a dyn IncludeResolver,
        options: InputOptions,
        selection: LocalIncludeSelection,
        mut analyze: impl FnMut(ExpandedBlock, &mut Budget) -> diagrs_core::Block + 'a,
    ) -> impl Iterator<Item = diagrs_core::Block> + 'a {
        let mut budget = Budget::new(options.limits);
        self.blocks.iter().map(move |block| {
            if block.dialect.is_data() {
                return crate::data::analyze(&self.source, block, options.limits);
            }
            let expanded = Expander::new(
                &self.source,
                resolver,
                options.permissions,
                selection,
                &mut budget,
            )
            .expand(&self.source, block);
            analyze(expanded, &mut budget)
        })
    }
}

#[derive(Clone)]
struct BodyLine {
    text: String,
    origin: Origin,
    fragments: Vec<Range<usize>>,
    jaws_payload: bool,
}

impl BodyLine {
    fn is_literal(&self, artwork: &mut Option<&'static str>) -> bool {
        self.jaws_payload || crate::sprites::literal_line(artwork, &self.text)
    }
}

struct PendingOrigin {
    bytes: Range<usize>,
    origin: Origin,
    diagnostic: Option<Diagnostic>,
    fragments: Vec<Range<usize>>,
    jaws_payload: bool,
}

struct Procedure {
    parameters: Vec<Parameter>,
    body: Vec<BodyLine>,
    unquoted: bool,
}

impl Procedure {
    fn literal_arguments<'a>(&self, arguments: Vec<&'a str>) -> Option<Vec<Argument<'a, Value>>> {
        arguments
            .into_iter()
            .map(|text| {
                let (name, value) = tim_expression::named_argument(text)
                    .map_or((None, text), |(name, value)| (Some(name), value));
                (literal(value) || (self.unquoted && unquoted_words(value))).then(|| Argument {
                    name,
                    value: scalar_argument(value),
                })
            })
            .collect()
    }

    fn bind<T>(&self, arguments: &[Argument<'_, T>]) -> Option<Vec<Option<usize>>> {
        let mut positional = Vec::new();
        let mut named = HashMap::new();
        for (index, argument) in arguments.iter().enumerate() {
            if let Some(name) = argument.name {
                if named.insert(name, index).is_some() {
                    return None;
                }
            } else {
                positional.push(index);
            }
        }
        let mut positional = positional.into_iter();
        let mut bound = Vec::with_capacity(self.parameters.len());
        for parameter in &self.parameters {
            let index = named
                .remove(parameter.name.as_str())
                .or_else(|| positional.next());
            if index.is_none() && parameter.default.is_none() {
                return None;
            }
            bound.push(index);
        }
        (named.is_empty() && positional.next().is_none()).then_some(bound)
    }

    fn bound_values(&self, binding: Vec<Option<usize>>, values: Vec<Value>) -> Vec<Value> {
        self.parameters
            .iter()
            .zip(binding)
            .map(|(parameter, index)| match index {
                Some(index) => values[index].clone(),
                None => scalar_argument(parameter.default.as_deref().unwrap()),
            })
            .collect()
    }
}

struct Parameter {
    name: String,
    default: Option<String>,
}

pub(crate) struct Budget {
    depth: usize,
    operations: usize,
    output_bytes: usize,
    url_bytes: usize,
    output_exhausted: bool,
}

impl Budget {
    pub(crate) fn new(limits: ExpansionLimits) -> Self {
        Self {
            depth: limits.max_depth.min(ExpansionLimits::default().max_depth),
            operations: limits.max_operations,
            output_bytes: limits.max_output_bytes,
            url_bytes: limits.max_output_bytes,
            output_exhausted: false,
        }
    }

    pub(crate) fn charge_operation(&mut self, depth: usize) -> Result<(), &'static str> {
        if depth >= self.depth {
            return Err("Expansion depth limit reached");
        }
        if self.operations == 0 {
            return Err("Expansion operation limit reached");
        }
        if self.output_exhausted || self.output_bytes == 0 {
            return Err("Expansion output limit reached");
        }
        self.operations -= 1;
        Ok(())
    }

    pub(crate) fn remaining_bytes(&self) -> usize {
        self.output_bytes
    }

    pub(crate) fn charge_bytes(&mut self, size: usize) -> Result<(), &'static str> {
        self.output_bytes = self
            .output_bytes
            .checked_sub(size)
            .ok_or("Expansion output limit reached")?;
        Ok(())
    }
}

#[derive(Clone, Eq, Hash, PartialEq)]
enum ResourceIdentity {
    File(PathBuf),
    Url(String),
}

impl ResourceIdentity {
    fn new(path: &Path) -> Self {
        match path.to_str().filter(|value| http_url(value).is_some()) {
            // Path equality treats repeated separators as equivalent. URL paths
            // can distinguish them even after canonicalization.
            Some(url) => Self::Url(url.to_owned()),
            None => Self::File(path.to_owned()),
        }
    }
}

struct Expander<'a> {
    resolver: &'a dyn IncludeResolver,
    permissions: InputPermissions,
    local_include_selection: LocalIncludeSelection,
    budget: &'a mut Budget,
    files: Vec<SourceFile>,
    procedures: HashMap<String, Rc<Procedure>>,
    legacy_defines: HashMap<String, Rc<legacy_defines::LegacyDefine>>,
    functions: HashSet<String>,
    tim_functions: HashMap<String, Vec<Rc<Procedure>>>,
    tim_globals: HashMap<String, Value>,
    procedure_names: HashSet<String>,
    included: HashSet<PathBuf>,
    active_resources: HashSet<(ResourceIdentity, SelectionKey)>,
    subparts: HashMap<String, (PathBuf, Rc<Vec<BodyLine>>)>,
    text: String,
    entries: Vec<PendingOrigin>,
    diagnostics: Vec<Diagnostic>,
    creole: bool,
    sprite_payload: Option<&'static str>,
}

impl<'a> Expander<'a> {
    fn new(
        source: &SourceFile,
        resolver: &'a dyn IncludeResolver,
        permissions: InputPermissions,
        local_include_selection: LocalIncludeSelection,
        budget: &'a mut Budget,
    ) -> Self {
        Self {
            resolver,
            permissions,
            local_include_selection,
            budget,
            files: vec![source.clone()],
            procedures: HashMap::new(),
            legacy_defines: HashMap::new(),
            functions: HashSet::new(),
            tim_functions: HashMap::new(),
            tim_globals: HashMap::new(),
            procedure_names: HashSet::new(),
            included: HashSet::new(),
            active_resources: HashSet::new(),
            subparts: HashMap::new(),
            text: String::new(),
            entries: Vec::new(),
            diagnostics: Vec::new(),
            creole: false,
            sprite_payload: None,
        }
    }

    fn expand(mut self, source: &SourceFile, block: &AuthoredBlock) -> ExpandedBlock {
        self.diagnostics.extend(block.diagnostics.iter().cloned());
        self.creole = block.dialect == crate::Dialect::Creole;
        self.active_resources.insert((
            ResourceIdentity::new(source.path()),
            SelectionKey::Body(block.body.bytes().start),
        ));
        self.expand_file(source, block.body.clone(), None, None, 0);
        let text = ExpandedText::new(self.text);
        let map = self
            .entries
            .into_iter()
            .map(|entry| OriginEntry {
                expanded: text.span(entry.bytes).unwrap(),
                origin: entry.origin,
                diagnostic: entry.diagnostic,
                fragments: entry.fragments,
                jaws_payload: entry.jaws_payload,
            })
            .collect();
        ExpandedBlock {
            layout_comments: block.layout_comments.clone(),
            creole: block.dialect == crate::Dialect::Creole,
            source: block.span.clone(),
            text,
            files: self.files,
            map,
            diagnostics: self.diagnostics,
        }
    }

    fn expand_file(
        &mut self,
        source: &SourceFile,
        span: SourceSpan,
        parent: Option<&Origin>,
        ranges: Option<&[Range<usize>]>,
        depth: usize,
    ) {
        let mut input = expansion_lines(source, span, self.creole);
        let mut ranges = ranges.map(|ranges| ranges.iter().peekable());
        let mut next = |bytes| {
            let (text, span, _) = loop {
                if ranges
                    .as_mut()
                    .is_some_and(|ranges| ranges.peek().is_none())
                {
                    return None;
                }
                let item = input.next()?;
                let Some(ranges) = &mut ranges else {
                    break item;
                };
                let start = item.1.bytes().start;
                while ranges.peek().is_some_and(|range| range.end <= start) {
                    ranges.next();
                }
                if ranges.peek().is_some_and(|range| range.contains(&start)) {
                    break item;
                }
            };
            let mut origin = Origin::direct(span);
            if let Some(parent) = parent {
                origin.includes.clone_from(&parent.includes);
                origin.includes.push(parent.authored.clone());
                origin.invocations.clone_from(&parent.invocations);
            }
            Some(if text.len() < bytes || depth == 0 {
                let jaws_payload = text.jaws_payload;
                let (text, fragments) = text.into_parts();
                Ok(BodyLine {
                    text,
                    origin,
                    fragments,
                    jaws_payload,
                })
            } else {
                Err(origin)
            })
        };
        if self.creole {
            while let Some(mut line) = self.next_line(depth, &mut next) {
                let command = line.text.trim_start_matches(java_trim_space);
                let (keyword, argument) = block_directive(command);
                let compound = compound_end(keyword)
                    .filter(|_| keyword != "!function" || inline_return(argument).is_none());
                if let Some(end) = compound {
                    // This path expands standalone includes only. A body with
                    // unknown execution state must never dispatch a resource read.
                    self.collect_body(depth, &mut next, end, None);
                    self.problem(
                        line,
                        DiagnosticKind::Unsupported,
                        "Unsupported standalone Creole preprocessor block",
                    );
                } else if matches!(
                    directive(command),
                    "!include" | "!include_once" | "!include_many" | "!includeurl" | "!includesub"
                ) {
                    line.text = command.to_owned();
                    self.resource(line, depth);
                } else {
                    self.emit(line, None);
                }
            }
        } else {
            self.expand_lines(depth, next);
        }
    }

    // Generated commands are charged as they arrive, including commands buffered
    // in procedure bodies. The producer receives the remaining bytes before it copies text.
    fn next_line(
        &mut self,
        depth: usize,
        input: &mut impl FnMut(usize) -> Option<Result<BodyLine, Origin>>,
    ) -> Option<BodyLine> {
        if depth > 0 && self.budget.output_exhausted {
            return None;
        }
        match input(self.budget.output_bytes)? {
            Ok(line) => {
                if depth > 0 {
                    self.budget.output_bytes -= line.text.len() + 1;
                }
                Some(line)
            }
            Err(origin) => {
                self.budget.output_exhausted = true;
                self.diagnostics.push(Diagnostic::located(
                    DiagnosticKind::ExpansionLimit,
                    "Expansion output limit reached",
                    origin.authored,
                ));
                None
            }
        }
    }

    fn expand_lines(
        &mut self,
        depth: usize,
        mut input: impl FnMut(usize) -> Option<Result<BodyLine, Origin>>,
    ) {
        while let Some(line) = self.next_line(depth, &mut input) {
            if line.is_literal(&mut self.sprite_payload) {
                self.emit(line, None);
                continue;
            }
            let (keyword, signature) = block_directive(&line.text);
            if keyword == "!startsub" {
                self.define_subpart(line, depth, &mut input);
                continue;
            }
            let Some(end) = compound_end(keyword) else {
                self.expand_line(line, depth);
                continue;
            };

            if matches!(
                keyword,
                "!if" | "!ifdef" | "!ifndef" | "!while" | "!foreach"
            ) && line.origin.invocations.is_empty()
            {
                let effect = directive_permission(keyword).unwrap();
                let denial = effect.denial(self.permissions);
                let mut body = Vec::new();
                let closing = self.collect_body(
                    depth,
                    &mut input,
                    end,
                    denial.is_none().then_some(&mut body),
                );
                if let Some(denial) = denial {
                    self.deny(line, denial);
                } else if closing.is_none() {
                    self.problem(line, DiagnosticKind::Syntax, "Missing TIM block end");
                } else {
                    self.run_control(line, &body, depth);
                }
                continue;
            }

            let permission = directive_permission(keyword);
            let mut declaration = line.text.split_whitespace();
            let declaration = (declaration.next(), declaration.next());
            let function = keyword == "!function";
            let unquoted = declaration.0 == Some("!unquoted");
            let inline = function.then(|| inline_return(signature)).flatten();
            let signature = inline.map_or(signature, |(signature, _)| signature);
            let parameters = match declaration {
                (Some("!procedure" | "!function"), _) => procedure_signature(signature, false),
                (Some("!unquoted"), Some("procedure" | "function")) => {
                    procedure_signature(signature, true)
                }
                _ => None,
            };
            if let Some((name, _)) = &parameters {
                if !function {
                    self.procedure_names.insert((*name).to_owned());
                }
            }
            let executable = parameters.filter(|_| {
                (if function {
                    self.permissions.functions_and_expressions
                } else {
                    self.permissions.macros_and_procedures
                }) && line.origin.invocations.is_empty()
            });
            if keyword == "!function" {
                if let Some((name, _)) = signature.split_once('(') {
                    let name = name.trim_end();
                    if variable(name) {
                        self.functions.insert(name.to_owned());
                    }
                }
            }

            let mut body = Vec::new();
            let closing = if inline.is_some() {
                None
            } else {
                let storage = executable.as_ref().map(|_| &mut body);
                self.collect_body(depth, &mut input, end, storage)
            };

            if let Some((name, parameters)) = executable {
                if depth == 0 || !self.budget.output_exhausted {
                    let terminator = closing.as_ref().map(|item| item.text.as_str());
                    if function {
                        if let Some((_, value)) = inline {
                            body.push(BodyLine {
                                text: format!("!return {value}"),
                                origin: line.origin.clone(),
                                fragments: Vec::new(),
                                jaws_payload: false,
                            });
                        }
                        if inline.is_some()
                            || matches!(terminator, Some("!endfunction" | "!end function"))
                        {
                            let functions = self.tim_functions.entry(name.to_owned()).or_default();
                            functions
                                .retain(|defined| defined.parameters.len() != parameters.len());
                            functions.push(Rc::new(Procedure {
                                parameters,
                                body,
                                unquoted,
                            }));
                        } else {
                            self.problem(
                                line,
                                DiagnosticKind::Unsupported,
                                "Unsupported function terminator",
                            );
                        }
                    } else {
                        self.define(
                            name.to_owned(),
                            Procedure {
                                parameters,
                                body,
                                unquoted,
                            },
                            line,
                            terminator,
                        );
                    }
                }
            } else if let Some(denial) =
                permission.and_then(|effect| effect.denial(self.permissions))
            {
                self.deny(line, denial);
            } else {
                self.problem(
                    line,
                    DiagnosticKind::Unsupported,
                    "Unsupported preprocessor block",
                );
            }
        }
    }

    fn collect_body(
        &mut self,
        depth: usize,
        input: &mut impl FnMut(usize) -> Option<Result<BodyLine, Origin>>,
        end: &'static str,
        mut body: Option<&mut Vec<BodyLine>>,
    ) -> Option<BodyLine> {
        let mut ends = vec![end];
        let mut artwork = None;
        while let Some(item) = self.next_line(depth, input) {
            let (keyword, argument) = if !self.creole && item.is_literal(&mut artwork) {
                ("", "")
            } else {
                block_directive(item.text.trim_start_matches(java_trim_space))
            };
            if ends.last() == Some(&keyword) {
                ends.pop();
                if ends.is_empty() {
                    return Some(item);
                }
            } else if keyword != "!function" || inline_return(argument).is_none() {
                if let Some(end) = compound_end(keyword) {
                    ends.push(end);
                }
            }
            if let Some(body) = &mut body {
                body.push(item);
            }
        }
        None
    }

    fn define(
        &mut self,
        name: String,
        procedure: Procedure,
        line: BodyLine,
        closing: Option<&str>,
    ) {
        match closing {
            Some("!endprocedure") => {}
            Some(_) => {
                self.problem(
                    line,
                    DiagnosticKind::Unsupported,
                    "Unsupported procedure terminator",
                );
                return;
            }
            None => {
                self.problem(line, DiagnosticKind::Syntax, "Missing !endprocedure");
                return;
            }
        }
        self.procedures.insert(name, Rc::new(procedure));
    }

    fn expand_line(&mut self, line: BodyLine, depth: usize) {
        let Some(line) = self.expand_legacy_command(line, depth) else {
            return;
        };
        let keyword = directive(&line.text);
        match keyword {
            "!define" => self.define_legacy(line, &tim_runtime::Scope::default(), depth),
            "!undef" => self.undefine_legacy(line, depth),
            _ if Self::tim_assignment(&line.text) => self.run_assignment(line, depth),
            _ if resource_directive(keyword) => self.resource(line, depth),
            "!endprocedure" => {
                self.problem(line, DiagnosticKind::Syntax, "Unexpected !endprocedure")
            }
            "!endsub" => self.problem(line, DiagnosticKind::Syntax, "Unexpected !endsub"),
            _ if line.text[keyword.len()..].trim_start().starts_with('(')
                && (variable(keyword) || self.procedure_names.contains(keyword))
                && !self.functions.contains(keyword) =>
            {
                self.invoke(line, depth)
            }
            _ => match directive_permission(keyword) {
                Some(effect) => self.unsupported_effect(line, effect),
                None if line.text.starts_with('!') && keyword != "!pragma" => self.problem(
                    line,
                    DiagnosticKind::Unsupported,
                    "Unsupported preprocessor directive",
                ),
                None if has_expression(
                    line.text
                        .strip_prefix("sprite ")
                        .and_then(|text| text.split_once(char::is_whitespace).map(|(_, tail)| tail))
                        .unwrap_or(&line.text),
                ) =>
                {
                    self.run_interpolation(line, depth)
                }
                None => self.emit(line, None),
            },
        }
    }

    fn define_subpart(
        &mut self,
        line: BodyLine,
        depth: usize,
        input: &mut impl FnMut(usize) -> Option<Result<BodyLine, Origin>>,
    ) {
        let name = line.text["!startsub".len()..].trim();
        let mut body = Vec::new();
        let closing = self.collect_body(depth, input, "!endsub", Some(&mut body));
        if closing.is_none() {
            if !self.budget.output_exhausted {
                self.problem(line, DiagnosticKind::Syntax, "Missing !endsub");
            }
            return;
        }
        let mut artwork = None;
        if !include_selection::subpart_name(name)
            || body
                .iter()
                .any(|item| !item.is_literal(&mut artwork) && directive(&item.text) == "!startsub")
        {
            self.problem(line, DiagnosticKind::Syntax, "Invalid or nested !startsub");
            return;
        }
        let path = line.origin.authored.path().to_owned();
        let body = Rc::new(body);
        let key = (
            ResourceIdentity::new(&path),
            SelectionKey::Subpart(name.to_owned()),
        );
        if !self.active_resources.insert(key.clone()) {
            self.problem(line, DiagnosticKind::Include, "Recursive subpart");
            return;
        }
        self.subparts
            .insert(name.to_owned(), (path, Rc::clone(&body)));
        self.expand_subpart(&body, None, depth);
        self.active_resources.remove(&key);
    }

    fn expand_subpart(&mut self, body: &[BodyLine], caller: Option<&Origin>, depth: usize) {
        let mut input = body.iter();
        self.expand_lines(depth, |bytes| {
            let item = input.next()?;
            let mut origin = item.origin.clone();
            if let Some(caller) = caller {
                append_ancestry(&mut origin.includes, &caller.includes);
                origin.includes.push(caller.authored.clone());
                // The replay caller remains the primary invocation location.
                let mut invocations = caller.invocations.clone();
                append_ancestry(&mut invocations, &origin.invocations);
                origin.invocations = invocations;
            }
            Some(if depth == 0 || item.text.len() < bytes {
                Ok(BodyLine {
                    text: item.text.clone(),
                    origin,
                    fragments: item.fragments.clone(),
                    jaws_payload: item.jaws_payload,
                })
            } else {
                Err(origin)
            })
        });
    }

    fn current_subpart(&mut self, line: BodyLine, depth: usize) {
        let name = line.text["!includesub".len()..].trim();
        if has_expression(name) {
            self.unsupported_effect(line, Effect::Expressions);
            return;
        }
        let Some((path, body)) = self.subparts.get(name) else {
            self.problem(
                line,
                DiagnosticKind::Include,
                "Could not find named subpart",
            );
            return;
        };
        let key = (
            ResourceIdentity::new(path),
            SelectionKey::Subpart(name.to_owned()),
        );
        let body = Rc::clone(body);
        if let Err(message) = self.budget.charge_operation(depth) {
            self.limit(line, message);
            return;
        }
        if !self.active_resources.insert(key.clone()) {
            self.problem(line, DiagnosticKind::Include, "Recursive subpart");
            return;
        }
        self.expand_subpart(&body, Some(&line.origin), depth + 1);
        self.active_resources.remove(&key);
    }

    fn resource(&mut self, line: BodyLine, depth: usize) {
        let keyword = directive(&line.text);
        let argument = line.text[keyword.len()..].trim();
        if argument.is_empty() {
            self.problem(
                line,
                DiagnosticKind::Syntax,
                "Expected a resource identifier",
            );
            return;
        }

        if keyword == "!includesub" && !argument.contains('!') {
            self.current_subpart(line, depth);
            return;
        }
        let (target, mut suffix) = match keyword {
            "!includesub" => argument.split_once('!'),
            "!include" | "!includeurl" | "!include_once" | "!include_many" => {
                if unquote(argument).is_some() {
                    None
                } else {
                    argument.rsplit_once('!')
                }
            }
            _ => None,
        }
        .map_or((argument, None), |(target, suffix)| (target, Some(suffix)));
        let address = ResourceAddress::parse(keyword, target, &line.origin.authored);
        let effect = resource_effect(address.target());
        if let Some(denial) = effect.denial(self.permissions) {
            self.deny(line, denial);
            return;
        }
        if has_expression(argument) {
            self.unsupported_effect(line, Effect::Expressions);
            return;
        }
        if !matches!(
            keyword,
            "!include"
                | "!includeurl"
                | "!include_once"
                | "!include_many"
                | "!includesub"
                | "!theme"
        ) || !address.valid()
            || (suffix.is_some()
                && !matches!(address.target(), ResourceTarget::LocalFile(_))
                && (!matches!(address.target(), ResourceTarget::Url(_))
                    || keyword == "!includesub"))
        {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Unsupported resource address or directive",
            );
            return;
        }
        if self.local_include_selection == LocalIncludeSelection::FirstBlock
            && keyword != "!includesub"
            && matches!(address.target(), ResourceTarget::LocalFile(_))
        {
            suffix = None;
        }
        let remote = matches!(address.target(), ResourceTarget::Url(_));
        if !remote
            && suffix.is_some_and(|suffix| {
                suffix.is_empty()
                    || suffix.contains(['!', '"'])
                    || suffix.contains(char::is_whitespace)
                    || (keyword == "!includesub" && !include_selection::subpart_name(suffix))
            })
        {
            self.problem(line, DiagnosticKind::Include, "Invalid include selector");
            return;
        }
        if let Err(message) = self.budget.charge_operation(depth) {
            self.limit(line, message);
            return;
        }
        let request = ResourceRequest {
            target: address.target(),
            site: &line.origin.authored,
        };
        let max_url_bytes = self.budget.remaining_bytes().min(self.budget.url_bytes);
        let mut resource_name = &address.name;
        let legacy_address;
        let snapshot = if remote {
            if max_url_bytes == 0 {
                Err(UrlResourceError::LimitExceeded)
            } else if let Some(result) = self.resolver.resolve_url(request, max_url_bytes) {
                result
            } else {
                legacy_address = suffix
                    .take()
                    .map(|_| ResourceAddress::parse(keyword, argument, &line.origin.authored))
                    .filter(|legacy| {
                        legacy.valid() && matches!(legacy.target(), ResourceTarget::Url(_))
                    });
                let request = if let Some(legacy) = &legacy_address {
                    resource_name = &legacy.name;
                    ResourceRequest {
                        target: legacy.target(),
                        ..request
                    }
                } else {
                    request
                };
                self.resolver.resolve_resource(request).map_err(Into::into)
            }
        } else {
            self.resolver.resolve_resource(request).map_err(Into::into)
        };
        match snapshot {
            Ok(file) => {
                if !address.matches_identity(&file) {
                    self.deny(
                        line,
                        "resource class or invalid identity returned by resolver",
                    );
                    return;
                }
                if remote {
                    let size = file.text().len();
                    if size > max_url_bytes {
                        self.limit(line, "Resource response exceeds resolver limit");
                        return;
                    }
                    // Count the retained snapshot, including unselected frames and comments.
                    self.budget.url_bytes -= size;
                }
                let file_include = keyword != "!theme"
                    && (remote || matches!(address.target(), ResourceTarget::LocalFile(_)));
                let (span, selection) = if file_include {
                    let selection = if keyword == "!includesub" {
                        match include_selection::subpart(&file, suffix.unwrap_or_default()) {
                            Ok(selection) => selection,
                            Err(span) => {
                                self.files.push(file);
                                let diagnostic = Diagnostic::located(
                                    DiagnosticKind::Syntax,
                                    "Invalid !startsub name",
                                    span,
                                );
                                self.emit(line, Some(diagnostic));
                                return;
                            }
                        }
                    } else if remote {
                        include_selection::url_block(&file, suffix)
                    } else {
                        include_selection::block(&file, suffix)
                    };
                    let Some(selection) = selection else {
                        self.problem(
                            line,
                            DiagnosticKind::Include,
                            "Could not select include body",
                        );
                        return;
                    };
                    let span = if remote {
                        // A URL block is one contiguous range after its framing and metadata.
                        file.span(selection.ranges[0].clone()).unwrap()
                    } else {
                        file.full_span()
                    };
                    (span, Some(selection))
                } else {
                    let span = if keyword == "!theme" {
                        let start = if remote {
                            include_selection::after_bom(&file)
                        } else {
                            0
                        };
                        file.span(include_selection::without_metadata(
                            &file,
                            start..file.text().len(),
                        ))
                        .unwrap()
                    } else {
                        file.full_span()
                    };
                    (span, None)
                };
                let (selected, ranges) = selection
                    .map_or((SelectionKey::Whole, None), |Selection { key, ranges }| {
                        (key, (!remote).then_some(ranges))
                    });
                let key = (ResourceIdentity::new(file.path()), selected);
                if self.active_resources.contains(&key) {
                    self.problem(line, DiagnosticKind::Include, "Recursive include");
                    return;
                }
                // Java 1.2026.2 expands repeated URL and local includes in all three modes.
                if !file_include
                    && keyword != "!theme"
                    && !self.included.insert(file.path().to_owned())
                {
                    match keyword {
                        "!include_many" => {}
                        "!include_once" => {
                            self.problem(
                                line,
                                DiagnosticKind::Include,
                                "Repeated !include_once resource",
                            );
                            return;
                        }
                        _ => return,
                    }
                }
                self.files.push(file.clone());
                self.active_resources.insert(key.clone());
                self.expand_file(
                    &file,
                    span,
                    Some(&line.origin),
                    ranges.as_deref(),
                    depth + 1,
                );
                self.active_resources.remove(&key);
            }
            Err(UrlResourceError::NotFound) => {
                let message = format!("Could not resolve resource '{resource_name}'");
                let location = if remote {
                    &line.origin.authored
                } else {
                    line.origin.location()
                };
                let diagnostic =
                    Diagnostic::located(DiagnosticKind::Include, message, location.clone());
                self.emit(line, Some(diagnostic));
            }
            Err(UrlResourceError::LimitExceeded) => {
                self.limit(line, "Resource response exceeds resolver limit");
            }
            Err(UrlResourceError::Denied) => {
                let capability = format!("{} (destination refused by resolver)", effect.name());
                self.deny(line, &capability);
            }
        }
    }

    fn invoke(&mut self, line: BodyLine, depth: usize) {
        if let Some(denial) = Effect::Macros.denial(self.permissions) {
            self.deny(line, denial);
            return;
        }
        let Some((name, arguments)) = literal_call(&line.text) else {
            let args = line.text.split_once('(').unwrap().1;
            if matches!(tim_expression::parse(&line.text), Some(Expr::Call(..))) {
                self.run_interpolation(line, depth);
            } else if has_expression(args) {
                self.unsupported_effect(line, Effect::Expressions);
            } else {
                self.problem(
                    line,
                    DiagnosticKind::Unsupported,
                    "Unsupported procedure invocation",
                );
            }
            return;
        };
        let Some(procedure) = self.procedures.get(name).cloned() else {
            self.problem(line, DiagnosticKind::Unrecognized, "Unknown procedure");
            return;
        };
        let Some(arguments) = procedure.literal_arguments(arguments) else {
            self.run_interpolation(line, depth);
            return;
        };
        self.invoke_literals(&procedure, arguments, &line, depth);
    }

    fn invoke_literals(
        &mut self,
        procedure: &Procedure,
        arguments: Vec<Argument<'_, Value>>,
        line: &BodyLine,
        depth: usize,
    ) {
        let Some(binding) = procedure.bind(&arguments) else {
            self.problem(
                line.clone(),
                DiagnosticKind::Unsupported,
                "Unsupported procedure arguments",
            );
            return;
        };
        let values = arguments
            .into_iter()
            .map(|argument| argument.value)
            .collect();
        self.invoke_bound(
            procedure,
            procedure.bound_values(binding, values),
            line,
            depth,
        );
    }

    fn invoke_bound(
        &mut self,
        procedure: &Procedure,
        arguments: Vec<Value>,
        line: &BodyLine,
        depth: usize,
    ) {
        if let Err(message) = self.budget.charge_operation(depth) {
            self.limit(line.clone(), message);
            return;
        }
        if procedure.body.iter().any(|item| self.needs_tim(&item.text)) {
            self.run_tim_procedure(procedure, line, arguments, depth + 1);
            return;
        }
        let values: HashMap<_, _> = procedure
            .parameters
            .iter()
            .zip(arguments)
            .map(|(parameter, value)| (parameter.name.as_str(), value.to_string()))
            .collect();
        let mut body = procedure.body.iter();
        let mut artwork = None;
        self.expand_lines(depth + 1, |bytes| {
            let item = body.next()?;
            let mut origin = item.origin.clone();
            origin.invocations = line.origin.invocations.clone();
            origin.invocations.push(Invocation {
                site: line.origin.authored.clone(),
                definition: origin.authored.clone(),
                includes: line.origin.includes.clone(),
            });
            let text = if item.is_literal(&mut artwork) {
                (item.text.len() < bytes).then(|| item.text.clone())
            } else {
                substitute(&item.text, &values, bytes.saturating_sub(1))
            };
            Some(match text {
                Some(text) if bytes > 0 => {
                    let fragments = if text == item.text {
                        item.fragments.clone()
                    } else {
                        Vec::new()
                    };
                    Ok(BodyLine {
                        text,
                        origin,
                        fragments,
                        jaws_payload: item.jaws_payload,
                    })
                }
                _ => Err(origin),
            })
        });
    }

    fn unsupported_effect(&mut self, line: BodyLine, effect: Effect) {
        if let Some(denial) = effect.denial(self.permissions) {
            self.deny(line, denial);
        } else {
            self.problem(line, DiagnosticKind::Unsupported, effect.unsupported());
        }
    }

    fn deny(&mut self, line: BodyLine, capability: &str) {
        let message = format!("PlantUML input permission denied: {capability}");
        let diagnostic = Diagnostic::located(
            DiagnosticKind::PolicyDenied,
            message,
            line.origin.authored.clone(),
        );
        self.emit(line, Some(diagnostic));
    }

    fn limit(&mut self, line: BodyLine, message: &'static str) {
        let diagnostic = Diagnostic::located(
            DiagnosticKind::ExpansionLimit,
            message,
            line.origin.authored.clone(),
        );
        self.emit(line, Some(diagnostic));
    }

    fn problem(&mut self, line: BodyLine, kind: DiagnosticKind, message: impl Into<String>) {
        let diagnostic = Diagnostic::located(kind, message, line.origin.location().clone());
        self.emit(line, Some(diagnostic));
    }

    fn emit(&mut self, line: BodyLine, diagnostic: Option<Diagnostic>) {
        let start = self.text.len();
        self.text.push_str(&line.text);
        self.entries.push(PendingOrigin {
            bytes: start..self.text.len(),
            origin: line.origin,
            diagnostic,
            fragments: line.fragments,
            jaws_payload: line.jaws_payload,
        });
        self.text.push('\n');
    }
}

#[derive(Clone, Copy)]
enum Effect {
    LocalFiles,
    BundledLibraries,
    Urls,
    Macros,
    Expressions,
    Conditionals,
    Loops,
}

impl Effect {
    fn denial(self, permissions: InputPermissions) -> Option<&'static str> {
        let granted = match self {
            Self::LocalFiles => permissions.local_files,
            Self::BundledLibraries => permissions.bundled_libraries,
            Self::Urls => permissions.urls,
            Self::Macros => permissions.macros_and_procedures,
            Self::Expressions => permissions.functions_and_expressions,
            Self::Conditionals => permissions.conditionals,
            Self::Loops => permissions.loops,
        };
        (!granted).then(|| self.name())
    }

    fn name(self) -> &'static str {
        match self {
            Self::LocalFiles => "local_files",
            Self::BundledLibraries => "bundled_libraries",
            Self::Urls => "urls",
            Self::Macros => "macros_and_procedures",
            Self::Expressions => "functions_and_expressions",
            Self::Conditionals => "conditionals",
            Self::Loops => "loops",
        }
    }

    fn unsupported(self) -> &'static str {
        match self {
            Self::Expressions => "Unsupported preprocessor expression",
            _ => "Unsupported preprocessor directive",
        }
    }
}

fn directive_permission(keyword: &str) -> Option<Effect> {
    match keyword {
        "!procedure" | "!define" | "!definelong" | "!undef" => Some(Effect::Macros),
        "!function" | "!return" | "!local" | "!global" | "!assert" => Some(Effect::Expressions),
        "!if" | "!ifdef" | "!ifndef" | "!elseif" => Some(Effect::Conditionals),
        "!while" | "!foreach" => Some(Effect::Loops),
        _ => None,
    }
}

fn append_ancestry<T: Clone + PartialEq>(ancestry: &mut Vec<T>, additional: &[T]) {
    let shared = ancestry
        .iter()
        .zip(additional)
        .take_while(|(existing, additional)| existing == additional)
        .count();
    ancestry.extend_from_slice(&additional[shared..]);
}

fn unquote(text: &str) -> Option<&str> {
    text.strip_prefix('"')?.strip_suffix('"')
}

fn resource_directive(keyword: &str) -> bool {
    matches!(
        keyword,
        "!include"
            | "!include_once"
            | "!include_many"
            | "!includeurl"
            | "!includesub"
            | "!import"
            | "!theme"
    )
}

fn resource_effect(target: ResourceTarget<'_>) -> Effect {
    match target {
        ResourceTarget::LocalFile(_) => Effect::LocalFiles,
        ResourceTarget::BundledLibrary(_) => Effect::BundledLibraries,
        ResourceTarget::Url(_) => Effect::Urls,
    }
}

struct ResourceAddress {
    effect: Effect,
    name: String,
    valid: bool,
}

impl ResourceAddress {
    fn parse(keyword: &str, argument: &str, site: &SourceSpan) -> Self {
        let (theme, target) = if keyword == "!theme" {
            match argument.to_ascii_lowercase().find(" from ") {
                Some(index) => (Some(argument[..index].trim()), argument[index + 6..].trim()),
                None => return Self::bundled(format!("themes/{argument}"), valid_name(argument)),
            }
        } else {
            (None, argument)
        };
        let quoted = unquote(target);
        let target = quoted.unwrap_or(target);
        if let Some(name) = target
            .strip_prefix('<')
            .and_then(|name| name.strip_suffix('>'))
        {
            return Self::bundled(name.to_owned(), theme.is_none());
        }
        let base = site.path().to_str().unwrap_or_default();
        let base_url = http_url(base);
        let valid_theme = theme.is_none_or(valid_name);
        let theme_file = theme.map(|name| format!("puml-theme-{name}.puml"));
        if keyword == "!includeurl" || target.contains("://") || base_url.is_some() {
            let url = match base_url {
                Some(base) => base.join(target).ok().filter(is_http),
                None => http_url(target),
            };
            let url = url.and_then(|mut url| {
                if let Some(file) = &theme_file {
                    url.path_segments_mut().ok()?.pop_if_empty().push(file);
                }
                safe_url(&url).then_some(url)
            });
            return Self {
                effect: Effect::Urls,
                valid: valid_theme && url.is_some(),
                name: url.map_or_else(|| target.to_owned(), Into::into),
            };
        }
        let path = Path::new(target);
        let valid = valid_theme
            && !target.is_empty()
            && !path.is_absolute()
            && !target.contains(['!', ':', '<', '>', '"', '\x5c'])
            && (quoted.is_some() || !target.contains(char::is_whitespace));
        let path = theme_file.map_or_else(
            || path.to_owned(),
            |file| {
                path.components()
                    .filter(|part| *part != std::path::Component::CurDir)
                    .collect::<std::path::PathBuf>()
                    .join(file)
            },
        );
        if let Some(base) = base.strip_prefix("<stdlib>/") {
            let joined = Path::new(base).parent().unwrap_or(Path::new("")).join(path);
            let name = joined.to_string_lossy();
            let name = name.strip_suffix(".puml").unwrap_or(&name);
            return Self::bundled(name.to_owned(), valid);
        }
        Self {
            effect: Effect::LocalFiles,
            name: path.to_string_lossy().into_owned(),
            valid,
        }
    }

    fn bundled(name: String, valid: bool) -> Self {
        let valid = valid && name.split('/').all(valid_name);
        Self {
            effect: Effect::BundledLibraries,
            name,
            valid,
        }
    }

    fn matches_identity(&self, file: &SourceFile) -> bool {
        let identity = file.path().to_str().unwrap_or_default();
        match self.effect {
            Effect::Urls => http_url(identity).is_some_and(|url| safe_url(&url)),
            Effect::LocalFiles => !identity.contains("://") && !identity.starts_with("<stdlib>/"),
            // Embedders may give bundled resources virtual source names.
            Effect::BundledLibraries => !identity.contains("://"),
            _ => false,
        }
    }

    fn valid(&self) -> bool {
        self.valid
    }

    fn target(&self) -> ResourceTarget<'_> {
        match self.effect {
            Effect::LocalFiles => ResourceTarget::LocalFile(Path::new(&self.name)),
            Effect::BundledLibraries => ResourceTarget::BundledLibrary(&self.name),
            Effect::Urls => ResourceTarget::Url(&self.name),
            _ => unreachable!("resource effect"),
        }
    }
}

fn valid_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

fn http_url(text: &str) -> Option<Url> {
    Url::parse(text).ok().filter(is_http)
}

fn is_http(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") && url.has_host()
}

fn safe_url(url: &Url) -> bool {
    url.fragment().is_none() && url.username().is_empty() && url.password().is_none()
}

fn directive(line: &str) -> &str {
    line.split(|ch: char| ch.is_whitespace() || ch == '(')
        .next()
        .unwrap_or_default()
}

// Recognize compound boundaries even for declarations outside the executable subset.
pub(crate) fn block_directive(line: &str) -> (&str, &str) {
    let Some(rest) = line.strip_prefix('!') else {
        return ("", line);
    };
    // PlantUML control-flow keywords end at a word boundary, as in !if$flag.
    let end = rest
        .find(|ch: char| !ch.is_alphanumeric() && ch != '_')
        .unwrap_or(rest.len());
    let keyword = &line[..end + 1];
    let argument = line[keyword.len()..].trim_start();
    if matches!(keyword, "!final" | "!unquoted") {
        let mut remainder = argument;
        while let Some((modifier, tail)) = remainder.split_once(char::is_whitespace) {
            if !matches!(modifier, "final" | "unquoted") {
                break;
            }
            remainder = tail.trim_start();
        }
        match directive(remainder) {
            "function" => return ("!function", remainder["function".len()..].trim_start()),
            "procedure" => return ("!procedure", remainder["procedure".len()..].trim_start()),
            _ => {}
        }
    }
    if matches!(keyword, "!endprocedure" | "!enddefinelong")
        || keyword == "!end"
            && matches!(directive(argument), "function" | "procedure" | "definelong")
    {
        return ("!endfunction", "");
    }
    (keyword, argument)
}

pub(crate) fn inline_return(signature: &str) -> Option<(&str, &str)> {
    let (_, arguments) = signature.split_once('(')?;
    let mut depth = 1;
    let mut quote = None;
    for (offset, ch) in arguments.char_indices() {
        match (quote, ch) {
            (Some(delimiter), ch) if delimiter == ch => quote = None,
            (None, '"' | '\'') => quote = Some(ch),
            (None, '(') => depth += 1,
            (None, ')') => {
                depth -= 1;
                if depth == 0 {
                    let tail = arguments[offset + 1..].trim_start();
                    let value = tail
                        .strip_prefix('!')
                        .unwrap_or(tail)
                        .strip_prefix("return")?;
                    return value
                        .starts_with(|ch: char| !ch.is_alphanumeric() && ch != '_')
                        .then(|| {
                            (
                                &signature[..signature.len() - arguments.len() + offset + 1],
                                value.trim_start(),
                            )
                        });
                }
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn compound_end(directive: &str) -> Option<&'static str> {
    match directive {
        "!procedure" | "!function" | "!definelong" => Some("!endfunction"),
        "!if" | "!ifdef" | "!ifndef" => Some("!endif"),
        "!while" => Some("!endwhile"),
        "!foreach" => Some("!endfor"),
        "!startsub" => Some("!endsub"),
        _ => None,
    }
}

fn procedure_signature(signature: &str, unquoted: bool) -> Option<(&str, Vec<Parameter>)> {
    let (name, arguments) = literal_call(signature)?;
    if !variable(name) && !unquoted {
        return None;
    }
    let mut parameters: Vec<Parameter> = Vec::new();
    let mut optional = false;
    for argument in arguments {
        let (parameter, default) = match argument.split_once('=') {
            Some((parameter, default)) if parameter_default(default.trim()) => {
                optional = true;
                (parameter.trim(), Some(default.trim().to_owned()))
            }
            None if !optional => (argument, None),
            _ => return None,
        };
        if !variable(parameter) || parameters.iter().any(|prior| prior.name == parameter) {
            return None;
        }
        parameters.push(Parameter {
            name: parameter.to_owned(),
            default,
        });
    }
    Some((name, parameters))
}

/// Splits literal calls and procedure signatures, keeping quoted commas in the argument.
fn literal_call(line: &str) -> Option<(&str, Vec<&str>)> {
    let (name, args) = line.split_once('(')?;
    let name = name.trim_end();
    let args = args.strip_suffix(')')?;
    if !variable(name) && !identifier(name) {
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
            '(' | ')' if !quoted => return None,
            _ => {}
        }
    }
    if !args.trim().is_empty() {
        arguments.push(args[start..].trim());
    }
    (!quoted && arguments.iter().all(|arg| !arg.is_empty())).then_some((name, arguments))
}

fn scalar_argument(text: &str) -> Value {
    match tim_expression::parse(text) {
        Some(Expr::Literal(value)) => value,
        _ => Value::Text(unquote(text).unwrap_or(text).to_owned()),
    }
}

fn parameter_default(argument: &str) -> bool {
    literal(argument)
        || unquote(argument).is_some_and(|text| !text.contains('"') && !has_expression(text))
}

fn literal(arg: &str) -> bool {
    if let Some(quoted) = arg.strip_prefix('"').and_then(|arg| arg.strip_suffix('"')) {
        return !quoted.contains(['"', '\\']) && !has_expression(quoted);
    }
    identifier(arg)
        || arg
            .parse::<i64>()
            .is_ok_and(|value| value.to_string() == arg)
}

fn unquoted_words(text: &str) -> bool {
    let mut words = text.split_whitespace();
    words.next().is_some_and(identifier)
        && words.next().is_some_and(identifier)
        && words.all(identifier)
}

fn identifier(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn has_expression(text: &str) -> bool {
    text.match_indices(['$', '%']).any(|(offset, sigil)| {
        if sigil == "$" && sprite_dollar(&text[..offset]) {
            return false;
        }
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

fn sprite_dollar(prefix: &str) -> bool {
    let before_color = prefix.trim_end_matches(|ch: char| ch.is_ascii_alphanumeric());
    prefix.ends_with('<') || before_color.len() < prefix.len() && before_color.ends_with("<#")
}

fn substitute(text: &str, values: &HashMap<&str, String>, limit: usize) -> Option<String> {
    let mut output = String::new();
    let mut remaining = text;
    while let Some(offset) = remaining.find('$') {
        push_bounded(&mut output, &remaining[..offset], limit)?;
        let tail = &remaining[offset + 1..];
        let name_length = tail
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap_or(tail.len());
        let token = &remaining[offset..offset + name_length + 1];
        push_bounded(
            &mut output,
            values.get(token).map_or(token, String::as_str),
            limit,
        )?;
        remaining = &tail[name_length..];
    }
    push_bounded(&mut output, remaining, limit)?;
    Some(output)
}

fn push_bounded(output: &mut String, text: &str, limit: usize) -> Option<()> {
    if text.len() > limit - output.len() {
        return None;
    }
    output.push_str(text);
    Some(())
}
