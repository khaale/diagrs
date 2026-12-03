use std::{borrow::Cow, rc::Rc};

use diagrs_core::{DiagnosticKind, Invocation, Origin};

use super::{
    has_expression, identifier, push_bounded, tim_runtime::Scope, variable, BodyLine, Effect,
    Expander,
};

pub(super) struct LegacyDefine {
    parameters: Option<Vec<String>>,
    replacement: String,
    origin: Origin,
}

enum ExpansionError {
    Unsupported(&'static str),
    Limit(&'static str),
}

const OUTPUT_LIMIT: ExpansionError = ExpansionError::Limit("Expansion output limit reached");

impl Expander<'_> {
    pub(super) fn define_legacy(&mut self, line: BodyLine, scope: &Scope, depth: usize) {
        if let Some(denial) = Effect::Macros.denial(self.permissions) {
            self.deny(line, denial);
            return;
        }
        let Some((name, mut definition)) = LegacyDefine::parse(&line) else {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Unsupported legacy definition",
            );
            return;
        };
        if let Err(message) = self.budget.charge_operation(depth) {
            self.limit(line, message);
            return;
        }
        // Object definitions capture the value at declaration time. Parameterized
        // definitions are templates evaluated at each call.
        if definition.parameters.is_none() {
            match self.replace_legacy(&definition.replacement, &line.origin, depth + 1, &[]) {
                Ok(Some((replacement, invocations))) => {
                    definition.replacement = replacement;
                    definition.origin.invocations.extend(invocations);
                }
                Ok(None) => {}
                Err(error) => {
                    self.legacy_problem(line, error);
                    return;
                }
            }

            if has_expression(&definition.replacement) {
                match self.interpolate(
                    &definition.replacement,
                    &line,
                    scope,
                    depth + 1,
                    &mut definition.origin.invocations,
                ) {
                    Ok(replacement) => definition.replacement = replacement,
                    Err(diagnostic) => {
                        self.emit(line, Some(diagnostic));
                        return;
                    }
                }
            }
        }
        if let Err(message) = self.budget.charge_bytes(definition.replacement.len()) {
            self.limit(line, message);
            return;
        }
        self.legacy_defines
            .insert(name.to_owned(), Rc::new(definition));
    }

    pub(super) fn has_legacy_definition(&self, name: &str) -> bool {
        self.legacy_defines.contains_key(name)
    }

    pub(super) fn undefine_legacy(&mut self, line: BodyLine, depth: usize) {
        if let Some(denial) = Effect::Macros.denial(self.permissions) {
            self.deny(line, denial);
            return;
        }
        let name = line.text["!undef".len()..].trim();
        if !identifier(name) {
            self.problem(
                line,
                DiagnosticKind::Unsupported,
                "Unsupported legacy undefinition",
            );
        } else if let Err(message) = self.budget.charge_operation(depth) {
            self.limit(line, message);
        } else if self
            .legacy_defines
            .get(name)
            .is_some_and(|definition| definition.parameters.is_none())
        {
            self.legacy_defines.remove(name);
        }
    }

    pub(super) fn expand_legacy_command(
        &mut self,
        mut line: BodyLine,
        depth: usize,
    ) -> Option<BodyLine> {
        if self.legacy_defines.is_empty() || line.text.starts_with('!') {
            return Some(line);
        }
        match self.replace_legacy(&line.text, &line.origin, depth, &[]) {
            Ok(Some((text, invocations))) => {
                if text.trim_start().starts_with('!') || text.contains(['\n', '\r']) {
                    self.problem(
                        line,
                        DiagnosticKind::Unsupported,
                        "Unsupported generated legacy command",
                    );
                    return None;
                }
                if let Err(message) = self.budget.charge_bytes(text.len() + 1) {
                    self.limit(line, message);
                    return None;
                }
                line.text = text.trim().to_owned();
                line.origin.invocations.extend(invocations);
                line.fragments.clear();
                Some(line)
            }
            Ok(None) => Some(line),
            Err(error) => {
                self.legacy_problem(line, error);
                None
            }
        }
    }

    fn legacy_problem(&mut self, line: BodyLine, error: ExpansionError) {
        match error {
            ExpansionError::Unsupported(message) => {
                self.problem(line, DiagnosticKind::Unsupported, message)
            }
            ExpansionError::Limit(message) => self.limit(line, message),
        }
    }

    fn replace_legacy(
        &mut self,
        text: &str,
        site: &Origin,
        depth: usize,
        parameters: &[(&str, &str)],
    ) -> Result<Option<(String, Vec<Invocation>)>, ExpansionError> {
        let mut output = String::new();
        let mut invocations = Vec::new();
        let mut copied = 0;
        let mut cursor = 0;
        while let Some(start) = text[cursor..].find(word_char).map(|pos| cursor + pos) {
            let end = word_end(text, start);
            cursor = end;
            let name = &text[start..end];
            let replacement =
                if let Some((_, value)) = parameters.iter().find(|(param, _)| *param == name) {
                    Cow::Borrowed(*value)
                } else {
                    let Some(definition) = self.legacy_defines.get(name).cloned() else {
                        continue;
                    };
                    if definition.parameters.is_some() && !text[end..].starts_with('(') {
                        continue;
                    }
                    self.budget
                        .charge_operation(depth)
                        .map_err(ExpansionError::Limit)?;
                    invocations.push(Invocation {
                        site: site.authored.clone(),
                        definition: definition.origin.authored.clone(),
                        includes: definition.origin.includes.clone(),
                    });
                    let expanded = self.expand_legacy_replacement(
                        &definition,
                        site,
                        &text[end..],
                        depth,
                        parameters,
                        &mut invocations,
                    )?;
                    cursor += expanded.1;
                    Cow::Owned(expanded.0)
                };
            let limit = self.budget.remaining_bytes();
            push_bounded(&mut output, &text[copied..start], limit).ok_or(OUTPUT_LIMIT)?;
            push_bounded(&mut output, &replacement, limit).ok_or(OUTPUT_LIMIT)?;
            if text[cursor..].starts_with("##") {
                cursor += 2;
            }
            copied = cursor;
        }
        if copied == 0 {
            return Ok(None);
        }
        push_bounded(&mut output, &text[copied..], self.budget.remaining_bytes())
            .ok_or(OUTPUT_LIMIT)?;
        Ok(Some((output, invocations)))
    }
    fn expand_legacy_replacement(
        &mut self,
        definition: &LegacyDefine,
        site: &Origin,
        tail: &str,
        depth: usize,
        parameters: &[(&str, &str)],
        invocations: &mut Vec<Invocation>,
    ) -> Result<(String, usize), ExpansionError> {
        let Some(params) = &definition.parameters else {
            // Copying captured origins is part of the expansion work even when
            // the captured value is empty.
            for invocation in &definition.origin.invocations {
                self.budget
                    .charge_operation(depth)
                    .map_err(ExpansionError::Limit)?;
                invocations.push(invocation.clone());
            }
            if definition.replacement.len() > self.budget.remaining_bytes() {
                return Err(OUTPUT_LIMIT);
            }
            return Ok((definition.replacement.clone(), 0));
        };
        let (args, consumed) = arguments(tail)
            .filter(|(args, _)| args.len() == params.len())
            .ok_or(ExpansionError::Unsupported(
                "Unsupported legacy macro arguments",
            ))?;
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            let value = unquote_argument(arg);
            let value = match self.replace_legacy(value, site, depth + 1, parameters)? {
                Some((text, origins)) => {
                    invocations.extend(origins);
                    Cow::Owned(text)
                }
                None => Cow::Borrowed(value),
            };
            self.budget
                .charge_bytes(value.len())
                .map_err(ExpansionError::Limit)?;
            values.push(value);
        }
        let bindings: Vec<_> = params
            .iter()
            .map(String::as_str)
            .zip(values.iter().map(|value| value.as_ref()))
            .collect();
        let text = if let Some((text, origins)) = self.replace_legacy(
            &definition.replacement,
            &definition.origin,
            depth + 1,
            &bindings,
        )? {
            invocations.extend(origins);
            text
        } else {
            if definition.replacement.len() > self.budget.remaining_bytes() {
                return Err(OUTPUT_LIMIT);
            }
            definition.replacement.clone()
        };
        Ok((text, consumed))
    }
}

impl LegacyDefine {
    fn parse(line: &BodyLine) -> Option<(&str, Self)> {
        let text = line.text.strip_prefix("!define")?.trim_start();
        let end = word_end(text, 0);
        let name = &text[..end];
        if !identifier(name) {
            return None;
        }
        let (parameters, after) = if text[end..].starts_with('(') {
            let (params, after) = arguments(&text[end..])?;
            let mut names = Vec::new();
            for param in params {
                if (!identifier(param) && !variable(param))
                    || names.iter().any(|name| name == param)
                {
                    return None;
                }
                names.push(param.to_owned());
            }
            (Some(names), end + after)
        } else {
            (None, end)
        };
        let tail = &text[after..];
        if !tail.is_empty() && !tail.starts_with(char::is_whitespace) {
            return None;
        }
        let replacement = tail.trim_start();
        Some((
            name,
            Self {
                parameters,
                replacement: replacement.to_owned(),
                origin: line.origin.clone(),
            },
        ))
    }
}

fn arguments(text: &str) -> Option<(Vec<&str>, usize)> {
    let tail = text.strip_prefix('(')?;
    let mut args = Vec::new();
    let mut depth = 0;
    let mut quote = None;
    let mut start = 0;
    for (offset, ch) in tail.char_indices() {
        match (quote, ch) {
            (Some(delimiter), ch) if delimiter == ch => quote = None,
            (None, '"' | '\'') if tail[start..offset].trim().is_empty() => quote = Some(ch),
            (None, '(') => depth += 1,
            (None, ')') if depth > 0 => depth -= 1,
            (None, ')' | ',') if depth == 0 => {
                let arg = tail[start..offset].trim();
                if arg.is_empty() {
                    if ch == ')' && args.is_empty() {
                        return Some((args, offset + 2));
                    }
                    return None;
                }
                args.push(arg);
                if ch == ')' {
                    return Some((args, offset + 2));
                }
                start = offset + 1;
            }
            _ => {}
        }
    }
    None
}

fn unquote_argument(arg: &str) -> &str {
    for delimiter in ['"', '\''] {
        if let Some(text) = arg
            .strip_prefix(delimiter)
            .and_then(|text| text.strip_suffix(delimiter))
        {
            return text;
        }
    }
    arg
}

fn word_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | '$' | '%')
}

fn word_end(text: &str, start: usize) -> usize {
    text[start..]
        .find(|ch| !word_char(ch))
        .map_or(text.len(), |len| start + len)
}
