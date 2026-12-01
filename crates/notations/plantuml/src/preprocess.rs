use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    path::Path,
    rc::Rc,
};

use diagrs_core::{
    Diagnostic, DiagnosticKind, ExpandedText, ExpansionSpan, Invocation, Origin, SourceFile,
    SourceSpan,
};

use crate::document::{lines, AuthoredBlock, Document};

use crate::input::{
    ExpansionLimits, IncludeResolver, InputOptions, InputPermissions, ResourceError,
    ResourceRequest, ResourceTarget,
};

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
    /// Expands a block with restrictive defaults.
    pub fn expand(&self, index: usize, resolver: &dyn IncludeResolver) -> Option<ExpandedBlock> {
        self.expand_with_options(index, resolver, InputOptions::default())
    }

    pub fn expand_with_options(
        &self,
        index: usize,
        resolver: &dyn IncludeResolver,
        options: InputOptions,
    ) -> Option<ExpandedBlock> {
        let block = self.blocks.get(index)?;
        let mut budget = Budget::new(options.limits);
        Some(
            Expander::new(&self.source, resolver, options.permissions, &mut budget)
                .expand(&self.source, block),
        )
    }

    pub(crate) fn expand_all<'a>(
        &'a self,
        resolver: &'a dyn IncludeResolver,
        options: InputOptions,
    ) -> impl Iterator<Item = ExpandedBlock> + 'a {
        let mut budget = Budget::new(options.limits);
        self.blocks.iter().map(move |block| {
            Expander::new(&self.source, resolver, options.permissions, &mut budget)
                .expand(&self.source, block)
        })
    }
}

struct BodyLine {
    text: String,
    origin: Origin,
}

struct Procedure {
    parameters: Vec<String>,
    body: Vec<BodyLine>,
}

struct Budget {
    depth: usize,
    operations: usize,
    output_bytes: usize,
    output_exhausted: bool,
}

impl Budget {
    fn new(limits: ExpansionLimits) -> Self {
        Self {
            depth: limits.max_depth.min(ExpansionLimits::default().max_depth),
            operations: limits.max_operations,
            output_bytes: limits.max_output_bytes,
            output_exhausted: false,
        }
    }

    fn charge_operation(&mut self, depth: usize) -> Result<(), &'static str> {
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
}

struct Expander<'a> {
    resolver: &'a dyn IncludeResolver,
    permissions: InputPermissions,
    budget: &'a mut Budget,
    files: Vec<SourceFile>,
    procedures: HashMap<String, Rc<Procedure>>,
    functions: HashSet<String>,
    text: String,
    entries: Vec<(Range<usize>, Origin, Option<Diagnostic>)>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Expander<'a> {
    fn new(
        source: &SourceFile,
        resolver: &'a dyn IncludeResolver,
        permissions: InputPermissions,
        budget: &'a mut Budget,
    ) -> Self {
        Self {
            resolver,
            permissions,
            budget,
            files: vec![source.clone()],
            procedures: HashMap::new(),
            functions: HashSet::new(),
            text: String::new(),
            entries: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    fn expand(mut self, source: &SourceFile, block: &AuthoredBlock) -> ExpandedBlock {
        self.diagnostics.extend(block.diagnostics.iter().cloned());
        self.expand_file(source, block.body.clone(), &[], 0);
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
            diagnostics: self.diagnostics,
        }
    }

    fn expand_file(
        &mut self,
        source: &SourceFile,
        span: SourceSpan,
        includes: &[SourceSpan],
        depth: usize,
    ) {
        let mut input = lines(source, span);
        self.expand_lines(depth, |bytes| {
            let (text, span, _) = input.next()?;
            let mut origin = Origin::direct(span);
            origin.includes = includes.to_vec();
            Some(if text.len() < bytes || depth == 0 {
                Ok(BodyLine {
                    text: text.to_owned(),
                    origin,
                })
            } else {
                Err(origin)
            })
        });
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
            let (keyword, signature) = block_directive(&line.text);
            let Some(end) = compound_end(keyword) else {
                self.expand_line(line, depth);
                continue;
            };

            let permission = directive_permission(keyword);
            let define = directive(&line.text) == "!procedure"
                && self.permissions.macros_and_procedures
                && line.origin.invocations.is_empty();
            if keyword == "!function" {
                if let Some((name, _)) = signature.split_once('(') {
                    let name = name.trim_end();
                    if variable(name) {
                        self.functions.insert(name.to_owned());
                    }
                }
            }

            let mut body = Vec::new();
            let closing = if keyword == "!function" && inline_return(signature) {
                None
            } else {
                self.collect_body(depth, &mut input, end, define.then_some(&mut body))
            };

            if define {
                if depth == 0 || !self.budget.output_exhausted {
                    let terminator = closing.as_ref().map(|item| item.text.as_str());
                    self.define(line, body, terminator);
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
        while let Some(item) = self.next_line(depth, input) {
            let (keyword, argument) = block_directive(&item.text);
            if ends.last() == Some(&keyword) {
                ends.pop();
                if ends.is_empty() {
                    return Some(item);
                }
            } else if keyword != "!function" || !inline_return(argument) {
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

    fn define(&mut self, line: BodyLine, body: Vec<BodyLine>, closing: Option<&str>) {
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
                    Rc::new(Procedure {
                        parameters: parameters.into_iter().map(str::to_owned).collect(),
                        body,
                    }),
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

    fn expand_line(&mut self, line: BodyLine, depth: usize) {
        let keyword = directive(&line.text);
        match keyword {
            "!include" | "!include_once" | "!include_many" | "!includeurl" | "!includesub"
            | "!import" | "!theme" => self.resource(line, depth),
            "!endprocedure" => {
                self.problem(line, DiagnosticKind::Syntax, "Unexpected !endprocedure")
            }
            _ if line.text.starts_with('$')
                && line.text.contains('(')
                && variable(keyword)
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
                None if has_expression(&line.text) => {
                    self.unsupported_effect(line, Effect::Expressions)
                }
                None => self.emit(line, None),
            },
        }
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

        let target = resource_target(keyword, argument);
        let effect = match target {
            ResourceTarget::LocalFile(_) => Effect::LocalFiles,
            ResourceTarget::BundledLibrary(_) => Effect::BundledLibraries,
            ResourceTarget::Url(_) => Effect::Urls,
        };
        if let Some(denial) = effect.denial(self.permissions) {
            self.deny(line, denial);
            return;
        }
        if has_expression(argument) {
            self.unsupported_effect(line, Effect::Expressions);
            return;
        }

        let ResourceTarget::LocalFile(relative) = target else {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Unsupported resource class",
            );
            return;
        };
        if relative.as_os_str().is_empty() {
            self.problem(line, DiagnosticKind::Syntax, "Expected an include path");
            return;
        }
        if keyword != "!include"
            || relative.is_absolute()
            || (unquote(argument).is_none() && argument.contains(char::is_whitespace))
            || argument.contains('!')
            || !line.origin.invocations.is_empty()
        {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Expected a local relative include outside a procedure",
            );
            return;
        }
        if let Err(message) = self.budget.charge_operation(depth) {
            self.limit(line, message);
            return;
        }
        let request = ResourceRequest {
            target,
            site: &line.origin.authored,
        };
        match self.resolver.resolve_resource(request) {
            Ok(file) => {
                let mut chain = line.origin.includes.clone();
                chain.push(line.origin.authored.clone());
                if chain.iter().any(|span| span.path() == file.path()) {
                    self.problem(line, DiagnosticKind::Include, "Recursive include");
                    return;
                }
                self.files.push(file.clone());
                self.expand_file(&file, file.full_span(), &chain, depth + 1);
            }
            Err(ResourceError::NotFound) => {
                let message = format!("Could not resolve include '{}'", relative.display());
                self.problem(line, DiagnosticKind::Include, message);
            }
            Err(ResourceError::Denied) => {
                self.deny(line, "local_files (destination refused by resolver)")
            }
        }
    }

    fn invoke(&mut self, line: BodyLine, depth: usize) {
        if let Some(denial) = Effect::Macros.denial(self.permissions) {
            self.deny(line, denial);
            return;
        }
        let Some((name, arguments)) = call(&line.text) else {
            let args = line.text.split_once('(').unwrap().1;
            if has_expression(args) {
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
        if !arguments.iter().all(|arg| literal(arg)) {
            self.unsupported_effect(line, Effect::Expressions);
            return;
        }
        let Some(procedure) = self.procedures.get(name).cloned() else {
            self.problem(line, DiagnosticKind::Unrecognized, "Unknown procedure");
            return;
        };
        if procedure.parameters.len() != arguments.len() {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Unsupported procedure arity",
            );
            return;
        }
        if let Err(message) = self.budget.charge_operation(depth) {
            self.limit(line, message);
            return;
        }
        let values: HashMap<_, _> = procedure
            .parameters
            .iter()
            .map(String::as_str)
            .zip(arguments.into_iter().map(|arg| unquote(arg).unwrap_or(arg)))
            .collect();
        let mut body = procedure.body.iter();
        self.expand_lines(depth + 1, |bytes| {
            let item = body.next()?;
            let mut origin = item.origin.clone();
            origin.invocations = line.origin.invocations.clone();
            origin.invocations.push(Invocation {
                site: line.origin.authored.clone(),
                definition: origin.authored.clone(),
                includes: line.origin.includes.clone(),
            });
            Some(
                match substitute(&item.text, &values, bytes.saturating_sub(1)) {
                    Some(text) if bytes > 0 => Ok(BodyLine { text, origin }),
                    _ => Err(origin),
                },
            )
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
        self.entries
            .push((start..self.text.len(), line.origin, diagnostic));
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
        let (granted, name) = match self {
            Self::LocalFiles => (permissions.local_files, "local_files"),
            Self::BundledLibraries => (permissions.bundled_libraries, "bundled_libraries"),
            Self::Urls => (permissions.urls, "urls"),
            Self::Macros => (permissions.macros_and_procedures, "macros_and_procedures"),
            Self::Expressions => (
                permissions.functions_and_expressions,
                "functions_and_expressions",
            ),
            Self::Conditionals => (permissions.conditionals, "conditionals"),
            Self::Loops => (permissions.loops, "loops"),
        };
        (!granted).then_some(name)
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

fn unquote(text: &str) -> Option<&str> {
    text.strip_prefix('"')?.strip_suffix('"')
}

fn resource_target<'a>(keyword: &str, argument: &'a str) -> ResourceTarget<'a> {
    let target = if keyword == "!theme" {
        let Some((_, target)) = argument.split_once(" from ") else {
            return ResourceTarget::BundledLibrary(argument);
        };
        target.trim()
    } else {
        argument
    };
    let target = unquote(target).unwrap_or(target);
    if keyword == "!includeurl" || target.contains("://") {
        ResourceTarget::Url(target)
    } else if let Some(name) = target.strip_prefix('<') {
        ResourceTarget::BundledLibrary(name.strip_suffix('>').unwrap_or(name))
    } else {
        ResourceTarget::LocalFile(Path::new(target))
    }
}

fn directive(line: &str) -> &str {
    line.split(|ch: char| ch.is_whitespace() || ch == '(')
        .next()
        .unwrap_or_default()
}

// Recognize compound boundaries even for declarations outside the executable subset.
fn block_directive(line: &str) -> (&str, &str) {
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

fn inline_return(signature: &str) -> bool {
    let Some((_, arguments)) = signature.split_once('(') else {
        return false;
    };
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
                    return tail.strip_prefix('!').unwrap_or(tail).starts_with("return");
                }
            }
            _ => {}
        }
    }
    false
}

fn compound_end(directive: &str) -> Option<&'static str> {
    match directive {
        "!procedure" | "!function" | "!definelong" => Some("!endfunction"),
        "!if" | "!ifdef" | "!ifndef" => Some("!endif"),
        "!while" => Some("!endwhile"),
        "!foreach" => Some("!endfor"),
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

fn substitute(text: &str, values: &HashMap<&str, &str>, limit: usize) -> Option<String> {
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
            values.get(token).copied().unwrap_or(token),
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
