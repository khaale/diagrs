use std::{cmp::Ordering, collections::HashMap};

use diagrs_core::{Diagnostic, DiagnosticKind, Invocation, Origin};

use super::{
    append_ancestry, block_directive, compound_end, directive, directive_permission, identifier,
    inline_return, literal_call, resource_directive, resource_effect, sprite_dollar, variable,
    BodyLine, Effect, Expander, Procedure, ResourceAddress,
};
use crate::tim_expression::{self, Argument, Expr, Value};

#[derive(Default)]
pub(super) struct Scope {
    overrides: HashMap<String, Value>,
    locals: HashMap<String, Value>,
}
impl Scope {
    fn is_parameter(&self, expr: &Expr) -> bool {
        matches!(expr, Expr::Variable(name) if self.overrides.contains_key(*name))
    }
}

type TimResult<T> = Result<T, Diagnostic>;

impl Expander<'_> {
    pub(super) fn tim_assignment(line: &str) -> bool {
        line.starts_with("!$") || line.starts_with("!global ") || line.starts_with("!local ")
    }

    pub(super) fn run_assignment(&mut self, line: BodyLine, depth: usize) {
        if let Err(diagnostic) = self.assign(&line, &mut Scope::default(), depth, true) {
            self.emit(line, Some(diagnostic));
        }
    }

    pub(super) fn run_control(&mut self, line: BodyLine, body: &[BodyLine], depth: usize) {
        let result = self.charge(&line, depth).and_then(|_| {
            self.execute_control(&line, body, &mut Scope::default(), depth, false, true)
        });
        if let Err(diagnostic) = result {
            self.emit(line, Some(diagnostic));
        }
    }

    pub(super) fn run_interpolation(&mut self, line: BodyLine, depth: usize) {
        let result = self.tim_command(&line, &Scope::default(), depth, false);
        if let Err(diagnostic) = result {
            self.emit(line, Some(diagnostic));
        }
    }

    pub(super) fn needs_tim(&self, text: &str) -> bool {
        let (keyword, _) = block_directive(text);
        matches!(
            keyword,
            "!if" | "!ifdef" | "!ifndef" | "!while" | "!foreach"
        ) || Self::tim_assignment(text)
            || text.contains('$')
                && matches!(
                    tim_expression::parse(text),
                    Some(Expr::Call(name, args)) if self.procedure_names.contains(name)
                        && args.iter().any(|arg| {
                            arg.name.is_some()
                                || matches!(arg.value, Expr::Variable(name) if variable(name))
                        })
                )
            || text.match_indices(['$', '%']).any(|(offset, _)| {
                matches!(
                    tim_expression::reference(&text[offset..]),
                    Some((Expr::Call(name, _), _)) if self.tim_functions.contains_key(name)
                )
            })
    }

    pub(super) fn run_tim_procedure(
        &mut self,
        procedure: &Procedure,
        call: &BodyLine,
        arguments: Vec<Value>,
        depth: usize,
    ) {
        let mut scope = parameters(procedure, arguments);
        let result = self
            .body_at_call(procedure, call)
            .and_then(|body| self.execute(&body, &mut scope, depth, false, false));
        if let Err(diagnostic) = result {
            self.emit(call.clone(), Some(diagnostic));
        }
    }

    fn body_at_call(&mut self, procedure: &Procedure, call: &BodyLine) -> TimResult<Vec<BodyLine>> {
        let bytes = procedure.body.iter().map(|line| line.text.len() + 1).sum();
        self.charge_bytes(bytes, call)?;
        Ok(procedure
            .body
            .iter()
            .map(|line| at_call(line, call))
            .collect())
    }

    fn execute(
        &mut self,
        body: &[BodyLine],
        scope: &mut Scope,
        depth: usize,
        function: bool,
        top_level: bool,
    ) -> TimResult<Option<(Value, Origin)>> {
        let mut cursor = 0;
        while let Some(line) = body.get(cursor) {
            self.charge(line, depth)?;
            cursor += 1;
            if line.jaws_payload && function {
                return Err(unsupported(line));
            }
            if !function && line.is_literal(&mut self.sprite_payload) {
                self.charge_bytes(line.text.len() + 1, line)?;
                self.emit(line.clone(), None);
                continue;
            }
            let (keyword, argument) = block_directive(&line.text);
            let result = if keyword == "!function" && inline_return(argument).is_some() {
                check(Effect::Expressions, self, line).and_then(|_| Err(unsupported(line)))
            } else if let Some(end) = compound_end(keyword) {
                let (nested, after) = block_contents(&body[cursor..], end)
                    .ok_or_else(|| error(line, DiagnosticKind::Syntax, "Missing TIM block end"))?;
                cursor += after;
                directive_permission(keyword)
                    .map_or(Ok(()), |effect| check(effect, self, line))
                    .and_then(|_| {
                        self.execute_control(line, nested, scope, depth, function, top_level)
                    })
            } else if Self::tim_assignment(&line.text) {
                self.assign(line, scope, depth, top_level).map(|()| None)
            } else if keyword == "!return" && function {
                let mut origin = line.origin.clone();
                let value =
                    self.expression_at(argument, line, scope, depth, &mut origin.invocations)?;
                return Ok(Some((value, origin)));
            } else if function {
                self.tim_command(line, scope, depth, true).map(|()| None)
            } else if let Some(line) = self.expand_legacy_command(line.clone(), depth) {
                self.tim_command(&line, scope, depth, false).map(|()| None)
            } else {
                Ok(None)
            };
            match result {
                Ok(Some(returned)) => return Ok(Some(returned)),
                Ok(None) => {}
                Err(diagnostic) if !function && diagnostic.kind == DiagnosticKind::PolicyDenied => {
                    self.emit(line.clone(), Some(diagnostic));
                }
                Err(diagnostic) => return Err(diagnostic),
            }
        }
        Ok(None)
    }

    fn execute_control(
        &mut self,
        line: &BodyLine,
        body: &[BodyLine],
        scope: &mut Scope,
        depth: usize,
        function: bool,
        top_level: bool,
    ) -> TimResult<Option<(Value, Origin)>> {
        let (keyword, argument) = block_directive(&line.text);
        match keyword {
            "!if" | "!ifdef" | "!ifndef" => {
                let take = if keyword == "!if" {
                    self.condition(argument, line, scope, depth)?
                } else {
                    if !identifier(argument) && !variable(argument) {
                        return Err(unsupported(line));
                    }
                    let exists = self.has_legacy_definition(argument)
                        || self.get(argument, scope).is_some()
                        || self.procedures.contains_key(argument)
                        || self.tim_functions.contains_key(argument);
                    exists == (keyword == "!ifdef")
                };
                if let Some(branch) = self.select_branch(take, body, scope, depth)? {
                    return self.execute(branch, scope, depth + 1, function, top_level);
                }
            }
            "!while" => {
                while self.condition(argument, line, scope, depth)? {
                    self.charge(line, depth)?;
                    let returned = self.execute(body, scope, depth + 1, function, top_level)?;
                    if returned.is_some() {
                        return Ok(returned);
                    }
                }
            }
            "!foreach" => {
                let rest = argument
                    .trim_start_matches(|ch: char| !ch.is_whitespace())
                    .trim_start();
                let name =
                    &argument[..argument.find(char::is_whitespace).unwrap_or(argument.len())];
                let expression = rest
                    .strip_prefix("in")
                    .filter(|text| text.starts_with(char::is_whitespace))
                    .filter(|_| variable(name))
                    .ok_or_else(|| unsupported(line))?;
                let Value::List(items) = self.expression(expression, line, scope, depth)? else {
                    return Err(unsupported(line));
                };
                for item in items.iter() {
                    self.charge(line, depth)?;
                    if let Value::Text(text) = item {
                        self.charge_bytes(text.len(), line)?;
                    }
                    self.tim_globals.insert(name.to_owned(), item.clone());
                    let returned = self.execute(body, scope, depth + 1, function, top_level)?;
                    if returned.is_some() {
                        return Ok(returned);
                    }
                }
            }
            _ => return Err(unsupported(line)),
        }
        Ok(None)
    }

    fn tim_command(
        &mut self,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
        function: bool,
    ) -> TimResult<()> {
        let mut origin = line.origin.clone();
        let (keyword, _) = block_directive(&line.text);
        if matches!(keyword, "!define" | "!undef") {
            check(Effect::Macros, self, line)?;
            if function {
                return Err(unsupported(line));
            }
            if keyword == "!define" {
                self.define_legacy(line.clone(), scope, depth);
            } else {
                self.undefine_legacy(line.clone(), depth);
            }
            return Ok(());
        }
        if let Some(Expr::Call(name, args)) = tim_expression::parse(&line.text) {
            if !function
                && self.procedure_names.contains(name)
                && !self.tim_functions.contains_key(name)
            {
                check(Effect::Macros, self, line)?;
                let Some(procedure) = self.procedures.get(name).cloned() else {
                    self.problem(
                        line.clone(),
                        DiagnosticKind::Unrecognized,
                        "Unknown procedure",
                    );
                    return Ok(());
                };
                let Some(binding) = procedure.bind(&args) else {
                    self.problem(
                        line.clone(),
                        DiagnosticKind::Unsupported,
                        "Unsupported procedure arguments",
                    );
                    return Ok(());
                };
                let values =
                    self.eval_arguments(&args, line, scope, depth, &mut origin.invocations, true)?;
                self.invoke_bound(
                    &procedure,
                    procedure.bound_values(binding, values),
                    &BodyLine {
                        origin,
                        ..line.clone()
                    },
                    depth,
                );
                return Ok(());
            }
            if name.starts_with('%') || self.tim_functions.contains_key(name) {
                check(Effect::Expressions, self, line)?;
                let (value, definition) =
                    self.eval_call(name, &args, line, scope, depth, &mut origin.invocations)?;
                if let Some(definition) = definition.filter(|_| !function) {
                    append_ancestry(&mut origin.invocations, &definition.invocations);
                    origin.authored = definition.authored;
                    origin.includes = definition.includes;
                    self.generated(value.to_string(), origin, line, depth)?;
                }
                return Ok(());
            }
        }
        // A known procedure can take literal multiword text outside the TIM
        // expression syntax. Reject other call shapes before interpolation.
        let name = directive(&line.text);
        if !function
            && self.procedure_names.contains(name)
            && !self.functions.contains(name)
            && line.text[name.len()..].trim_start().starts_with('(')
        {
            check(Effect::Macros, self, line)?;
            let procedure = self
                .procedures
                .get(name)
                .filter(|procedure| procedure.unquoted)
                .cloned()
                .ok_or_else(|| unsupported(line))?;
            let (_, arguments) = literal_call(&line.text).ok_or_else(|| unsupported(line))?;
            let arguments = procedure
                .literal_arguments(arguments)
                .ok_or_else(|| unsupported(line))?;
            self.invoke_literals(&procedure, arguments, line, depth);
            return Ok(());
        }
        if function {
            let (keyword, argument) = block_directive(&line.text);
            if resource_directive(keyword) && !argument.is_empty() {
                let address = ResourceAddress::parse(keyword, argument, &line.origin.authored);
                check(resource_effect(address.target()), self, line)?;
            }
            return Err(unsupported(line));
        }
        let text = self.interpolate(&line.text, line, scope, depth, &mut origin.invocations)?;
        self.generated(text, origin, line, depth)
    }

    fn generated(
        &mut self,
        text: String,
        origin: Origin,
        line: &BodyLine,
        depth: usize,
    ) -> TimResult<()> {
        if text.is_empty() {
            return Ok(());
        }
        if text.contains(['\n', '\r'])
            || (text.starts_with('!') && directive(&text) != directive(&line.text))
        {
            return Err(unsupported(line));
        }
        self.charge_bytes(text.len() + 1, line)?;
        let text = text.trim_end().to_owned();
        let fragments = if text == line.text && origin.authored == line.origin.authored {
            line.fragments.clone()
        } else {
            Vec::new()
        };
        let line = BodyLine {
            text,
            origin,
            fragments,
            jaws_payload: false,
        };
        if line.text.starts_with('!') {
            self.expand_line(line, depth);
        } else {
            // The command has already been interpolated. A literal dollar in
            // the result may belong to a sprite token or to authored text.
            self.emit(line, None);
        }
        Ok(())
    }

    pub(super) fn interpolate(
        &mut self,
        text: &str,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
        invocations: &mut Vec<Invocation>,
    ) -> TimResult<String> {
        let mut input = text;
        let mut output = String::new();
        while let Some(offset) = input.find(['$', '%']) {
            self.append(&mut output, &input[..offset], line)?;
            input = &input[offset..];
            let reference = if input.starts_with('$') && sprite_dollar(&output) {
                None
            } else {
                tim_expression::reference(input)
            };
            let Some((expr, tail)) = reference else {
                self.append(&mut output, &input[..1], line)?;
                input = &input[1..];
                continue;
            };
            if !scope.is_parameter(&expr) {
                check(Effect::Expressions, self, line)?;
            }
            let value = self.eval(&expr, line, scope, depth, invocations)?;
            self.append(&mut output, &value.to_string(), line)?;
            input = tail;
        }
        self.append(&mut output, input, line)?;
        Ok(output)
    }

    fn assign(
        &mut self,
        line: &BodyLine,
        scope: &mut Scope,
        depth: usize,
        top_level: bool,
    ) -> TimResult<()> {
        check(Effect::Expressions, self, line)?;
        self.charge(line, depth)?;
        let text = &line.text[1..];
        let global = text.strip_prefix("global ");
        let local = text.strip_prefix("local ");
        let Some((target, expr)) = global.or(local).unwrap_or(text).split_once('=') else {
            return Err(unsupported(line));
        };
        let target = target.trim();
        let default = target.strip_suffix('?');
        let name = default.unwrap_or(target).trim_end();
        if !variable(name) || (local.is_some() && top_level) {
            return Err(unsupported(line));
        }
        if default.is_some() && self.get(name, scope).is_some() {
            return Ok(());
        }
        let value = self.expression(expr, line, scope, depth)?;
        if top_level || global.is_some() {
            self.tim_globals.insert(name.to_owned(), value);
        } else if local.is_some() || scope.overrides.contains_key(name) {
            scope.overrides.insert(name.to_owned(), value);
        } else if let Some(global) = self.tim_globals.get_mut(name) {
            *global = value;
        } else {
            scope.locals.insert(name.to_owned(), value);
        }
        Ok(())
    }

    fn select_branch<'b>(
        &mut self,
        mut take: bool,
        body: &'b [BodyLine],
        scope: &Scope,
        depth: usize,
    ) -> TimResult<Option<&'b [BodyLine]>> {
        let mut start = 0;
        let mut nested = Vec::new();
        let mut artwork = None;
        for (index, item) in body.iter().enumerate() {
            if item.is_literal(&mut artwork) {
                continue;
            }
            let (keyword, argument) = block_directive(&item.text);
            if keyword == "!function" && inline_return(argument).is_some() {
                continue;
            }
            if nested.is_empty() && matches!(keyword, "!elseif" | "!else") {
                if take {
                    return Ok(Some(&body[start..index]));
                }
                take = keyword == "!else" || self.condition(argument, item, scope, depth)?;
                start = index + 1;
            } else {
                track_block(&mut nested, keyword);
            }
        }
        Ok(take.then_some(&body[start..]))
    }

    fn condition(
        &mut self,
        text: &str,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
    ) -> TimResult<bool> {
        match self.expression(text, line, scope, depth)? {
            Value::Bool(value) => Ok(value),
            Value::Int(value) => Ok(value != 0),
            Value::Text(value) => Ok(!value.is_empty()),
            Value::List(_) => Err(unsupported(line)),
        }
    }

    fn expression(
        &mut self,
        text: &str,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
    ) -> TimResult<Value> {
        self.expression_at(text, line, scope, depth, &mut Vec::new())
    }

    fn expression_at(
        &mut self,
        text: &str,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
        invocations: &mut Vec<Invocation>,
    ) -> TimResult<Value> {
        check(Effect::Expressions, self, line)?;
        let expr = tim_expression::parse(text).ok_or_else(|| unsupported(line))?;
        self.eval(&expr, line, scope, depth, invocations)
    }

    fn eval(
        &mut self,
        expr: &Expr,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
        invocations: &mut Vec<Invocation>,
    ) -> TimResult<Value> {
        self.charge(line, depth)?;
        let value = match expr {
            Expr::Literal(value) => Ok(value.clone()),
            Expr::List(items) => {
                for item in items {
                    self.charge(line, depth)?;
                    if let Value::Text(text) = item {
                        self.charge_bytes(text.len(), line)?;
                    }
                }
                Ok(Value::List(items.clone().into()))
            }
            Expr::Variable(name) => self
                .get(name, scope)
                .cloned()
                .ok_or_else(|| unsupported(line)),
            Expr::Call(name, args) => {
                let (value, origin) =
                    self.eval_call(name, args, line, scope, depth, invocations)?;
                if let Some(origin) = origin {
                    append_ancestry(invocations, &origin.invocations);
                }
                Ok(value)
            }
            Expr::Binary(operator, left, right) => {
                let left = self.eval(left, line, scope, depth, invocations)?;
                if (*operator == "&&" && left == Value::Bool(false))
                    || (*operator == "||" && left == Value::Bool(true))
                {
                    return Ok(left);
                }
                let right = self.eval(right, line, scope, depth, invocations)?;
                self.binary(operator, left, right, line)
            }
        }?;
        if let Value::Text(text) = &value {
            self.charge_bytes(text.len(), line)?;
        }
        Ok(value)
    }

    fn eval_arguments(
        &mut self,
        args: &[Argument<'_, Expr<'_>>],
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
        invocations: &mut Vec<Invocation>,
        procedure: bool,
    ) -> TimResult<Vec<Value>> {
        args.iter()
            .map(|arg| {
                let expr = &arg.value;
                if procedure && !scope.is_parameter(expr) && !matches!(expr, Expr::Literal(_)) {
                    // A plain identifier is also a literal in the restricted
                    // procedure path. Compound expressions still need a grant.
                    if let Expr::Variable(name) = expr {
                        if identifier(name) && self.get(name, scope).is_none() {
                            self.charge(line, depth)?;
                            self.charge_bytes(name.len(), line)?;
                            return Ok(Value::Text((*name).to_owned()));
                        }
                    }
                    check(Effect::Expressions, self, line)?;
                }
                self.eval(expr, line, scope, depth, invocations)
            })
            .collect()
    }

    fn eval_call(
        &mut self,
        name: &str,
        arguments: &[Argument<'_, Expr<'_>>],
        site: &BodyLine,
        scope: &Scope,
        depth: usize,
        invocations: &mut Vec<Invocation>,
    ) -> TimResult<(Value, Option<Origin>)> {
        if name.starts_with('%') {
            if arguments.iter().any(|arg| arg.name.is_some()) {
                return Err(unsupported(site));
            }
            let values = self.eval_arguments(arguments, site, scope, depth, invocations, false)?;
            return self
                .builtin(name, &values, scope, site, depth)
                .map(|value| (value, None));
        }

        // Invalid call arguments must be rejected before evaluating expressions
        // that can change the current expansion state.
        let functions = self
            .tim_functions
            .get(name)
            .ok_or_else(|| unsupported(site))?;
        let (procedure, binding) = functions
            .iter()
            .filter(|f| f.parameters.len() == arguments.len())
            .chain(
                functions
                    .iter()
                    .filter(|f| f.parameters.len() != arguments.len()),
            )
            .find_map(|f| f.bind(arguments).map(|bound| (f.clone(), bound)))
            .ok_or_else(|| unsupported(site))?;
        let values = self.eval_arguments(arguments, site, scope, depth, invocations, false)?;
        self.charge(site, depth)?;
        let mut scope = parameters(&procedure, procedure.bound_values(binding, values));
        let body = self.body_at_call(&procedure, site)?;
        let (value, origin) = self
            .execute(&body, &mut scope, depth + 1, true, false)?
            .ok_or_else(|| unsupported(site))?;
        Ok((value, Some(origin)))
    }

    fn builtin(
        &mut self,
        name: &str,
        args: &[Value],
        scope: &Scope,
        line: &BodyLine,
        depth: usize,
    ) -> TimResult<Value> {
        use Value::{Bool, Int, Text};
        let result = match (name, args) {
            ("%not", [Bool(value)]) => Bool(!value),
            ("%variable_exists", [Text(name)]) => Bool(self.get(name, scope).is_some()),
            ("%true", []) => Bool(true),
            ("%false", []) => Bool(false),
            ("%strlen", [Text(text)]) => Int(text.chars().count() as i64),
            ("%strpos", [Text(text), Text(needle)]) => Int(text
                .find(needle)
                .map_or(-1, |index| text[..index].chars().count() as i64)),
            ("%substr", [Text(text), Int(start), ..]) if (2..=3).contains(&args.len()) => {
                let count = match args.get(2) {
                    None => usize::MAX,
                    Some(Int(count)) => usize::try_from(*count).map_err(|_| unsupported(line))?,
                    _ => return Err(unsupported(line)),
                };
                let start = usize::try_from(*start).map_err(|_| unsupported(line))?;
                Text(text.chars().skip(start).take(count).collect())
            }
            ("%intval", [Text(text)]) => Int(text.parse().map_err(|_| unsupported(line))?),
            ("%intval", [Int(number)]) => Int(*number),
            ("%chr", [Int(code)]) => {
                let ch = u32::try_from(*code)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or_else(|| unsupported(line))?;
                Text(ch.to_string())
            }
            ("%get_variable_value", [Text(name)]) => self
                .get(name, scope)
                .cloned()
                .unwrap_or_else(|| Text(String::new())),
            ("%set_variable_value", [Text(name), value]) if variable(name) => {
                self.tim_globals.insert(name.clone(), value.clone());
                Text(String::new())
            }
            ("%splitstr", [Text(text), Text(delimiters)]) => {
                let mut items = Vec::new();
                for token in text
                    .split(|ch| delimiters.contains(ch))
                    .filter(|token| !token.is_empty())
                {
                    self.charge(line, depth)?;
                    self.charge_bytes(token.len(), line)?;
                    items.push(Text(token.to_owned()));
                }
                Value::List(items.into())
            }
            _ => return Err(unsupported(line)),
        };
        Ok(result)
    }

    fn binary(
        &self,
        operator: &str,
        left: Value,
        right: Value,
        line: &BodyLine,
    ) -> TimResult<Value> {
        use Value::{Bool, Int, Text};
        let ordering = match (&left, &right) {
            (Int(a), Int(b)) => Some(a.cmp(b)),
            (Text(a), Text(b)) => Some(a.cmp(b)),
            _ => None,
        };
        let overflow = || unsupported(line);
        Ok(match (operator, left, right) {
            ("==", a, b) => Bool(a == b),
            ("!=", a, b) => Bool(a != b),
            ("<", _, _) => Bool(ordering.ok_or_else(overflow)? == Ordering::Less),
            (">", _, _) => Bool(ordering.ok_or_else(overflow)? == Ordering::Greater),
            ("<=", _, _) => Bool(ordering.ok_or_else(overflow)? != Ordering::Greater),
            (">=", _, _) => Bool(ordering.ok_or_else(overflow)? != Ordering::Less),
            ("&&", Bool(a), Bool(b)) => Bool(a && b),
            ("||", Bool(a), Bool(b)) => Bool(a || b),
            ("+", Int(a), Int(b)) => Int(a.checked_add(b).ok_or_else(overflow)?),
            ("-", Int(a), Int(b)) => Int(a.checked_sub(b).ok_or_else(overflow)?),
            ("*", Int(a), Int(b)) => Int(a.checked_mul(b).ok_or_else(overflow)?),
            ("/", Int(a), Int(b)) => Int(a.checked_div(b).ok_or_else(overflow)?),
            ("+", a, b) => {
                let mut text = a.to_string();
                self.append(&mut text, &b.to_string(), line)?;
                Text(text)
            }
            _ => return Err(unsupported(line)),
        })
    }

    fn get<'b>(&'b self, name: &str, scope: &'b Scope) -> Option<&'b Value> {
        scope
            .overrides
            .get(name)
            .or_else(|| self.tim_globals.get(name))
            .or_else(|| scope.locals.get(name))
    }

    fn append(&self, output: &mut String, text: &str, line: &BodyLine) -> TimResult<()> {
        if text.len() > self.budget.output_bytes.saturating_sub(output.len()) {
            return Err(error(
                line,
                DiagnosticKind::ExpansionLimit,
                "Expansion output limit reached",
            ));
        }
        output.push_str(text);
        Ok(())
    }

    fn charge_bytes(&mut self, bytes: usize, line: &BodyLine) -> TimResult<()> {
        if bytes > self.budget.output_bytes {
            self.budget.output_exhausted = true;
            return Err(error(
                line,
                DiagnosticKind::ExpansionLimit,
                "Expansion output limit reached",
            ));
        }
        self.budget.output_bytes -= bytes;
        Ok(())
    }

    fn charge(&mut self, line: &BodyLine, depth: usize) -> TimResult<()> {
        self.budget
            .charge_operation(depth)
            .map_err(|message| error(line, DiagnosticKind::ExpansionLimit, message))
    }
}

fn parameters(procedure: &Procedure, arguments: Vec<Value>) -> Scope {
    Scope {
        overrides: procedure
            .parameters
            .iter()
            .zip(arguments)
            .map(|(parameter, value)| (parameter.name.clone(), value))
            .collect(),
        locals: HashMap::new(),
    }
}

fn block_contents<'a>(body: &'a [BodyLine], end: &str) -> Option<(&'a [BodyLine], usize)> {
    let mut nested = Vec::new();
    let mut artwork = None;
    for (index, line) in body.iter().enumerate() {
        if line.is_literal(&mut artwork) {
            continue;
        }
        let (keyword, argument) = block_directive(&line.text);
        if keyword == "!function" && inline_return(argument).is_some() {
            continue;
        }
        if nested.is_empty() && keyword == end {
            return Some((&body[..index], index + 1));
        }
        track_block(&mut nested, keyword);
    }
    None
}

fn track_block(nested: &mut Vec<&str>, keyword: &str) {
    if nested.last() == Some(&keyword) {
        nested.pop();
    } else if let Some(end) = compound_end(keyword) {
        nested.push(end);
    }
}

fn at_call(item: &BodyLine, call: &BodyLine) -> BodyLine {
    let mut origin = item.origin.clone();
    origin.invocations = call.origin.invocations.clone();
    origin.invocations.push(Invocation {
        site: call.origin.authored.clone(),
        definition: origin.authored.clone(),
        includes: call.origin.includes.clone(),
    });
    BodyLine {
        text: item.text.clone(),
        origin,
        fragments: item.fragments.clone(),
        jaws_payload: item.jaws_payload,
    }
}

fn check(effect: Effect, expander: &Expander, line: &BodyLine) -> TimResult<()> {
    if let Some(denied) = effect.denial(expander.permissions) {
        return Err(Diagnostic::located(
            DiagnosticKind::PolicyDenied,
            format!("PlantUML input permission denied: {denied}"),
            line.origin.authored.clone(),
        ));
    }
    Ok(())
}

fn unsupported(line: &BodyLine) -> Diagnostic {
    error(
        line,
        DiagnosticKind::Unsupported,
        "Unsupported TIM statement or expression",
    )
}

fn error(line: &BodyLine, kind: DiagnosticKind, message: &'static str) -> Diagnostic {
    Diagnostic::located(kind, message, line.origin.location().clone())
}
