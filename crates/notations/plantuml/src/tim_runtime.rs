use std::{cmp::Ordering, collections::HashMap};

use diagrs_core::{Diagnostic, DiagnosticKind, Invocation, Origin};

use super::{
    block_directive, compound_end, directive_permission, resource_directive, resource_effect,
    sprite_dollar, variable, BodyLine, Effect, Expander, Procedure, ResourceAddress,
};
use crate::tim_expression::{self, Expr, Value};

pub(super) type Scope = HashMap<String, Value>;
type TimResult<T> = Result<T, Diagnostic>;

impl Expander<'_> {
    pub(super) fn tim_assignment(line: &str) -> bool {
        line.starts_with("!$") || line.starts_with("!global ") || line.starts_with("!local ")
    }

    pub(super) fn run_assignment(&mut self, line: BodyLine, depth: usize) {
        if let Err(diagnostic) = self.assign(&line, &mut Scope::new(), depth, true) {
            self.emit(line, Some(diagnostic));
        }
    }

    pub(super) fn run_control(&mut self, line: BodyLine, body: &[BodyLine], depth: usize) {
        let (keyword, argument) = block_directive(&line.text);
        let mut scope = Scope::new();
        let result = (|| {
            self.charge(&line, depth)?;
            if keyword == "!if" {
                if let Some(branch) = self.select_branch(argument, body, &line, &scope, depth)? {
                    self.execute(branch, &mut scope, depth + 1, false, true)?;
                }
            } else {
                while self.condition(argument, &line, &scope, depth)? {
                    self.charge(&line, depth)?;
                    self.execute(body, &mut scope, depth + 1, false, true)?;
                }
            }
            Ok(())
        })();
        if let Err(diagnostic) = result {
            self.emit(line, Some(diagnostic));
        }
    }

    pub(super) fn run_interpolation(&mut self, line: BodyLine, depth: usize) {
        let result = self.tim_command(&line, &Scope::new(), depth, false);
        if let Err(diagnostic) = result {
            self.emit(line, Some(diagnostic));
        }
    }

    pub(super) fn needs_tim(&self, text: &str) -> bool {
        let (keyword, argument) = block_directive(text);
        if matches!(keyword, "!if" | "!while")
            && matches!(
                tim_expression::parse(argument),
                Some(
                    Expr::Binary("==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||", _, _)
                        | Expr::Variable(_)
                        | Expr::Call(_, _)
                        | Expr::Literal(Value::Bool(_))
                )
            )
        {
            return true;
        }
        Self::tim_assignment(text)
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
        call: BodyLine,
        arguments: Vec<Value>,
        depth: usize,
    ) {
        let mut scope = parameters(procedure, arguments);
        let result = self
            .body_at_call(procedure, &call)
            .and_then(|body| self.execute(&body, &mut scope, depth, false, false));
        if let Err(diagnostic) = result {
            self.emit(call, Some(diagnostic));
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
            if !function && crate::sprites::literal_line(&mut self.sprite_payload, &line.text) {
                self.charge_bytes(line.text.len() + 1, line)?;
                self.emit(line.clone(), None);
                continue;
            }
            let (keyword, argument) = block_directive(&line.text);
            if let Some(end) = compound_end(keyword) {
                let (nested, after) = block_contents(&body[cursor..], end)
                    .ok_or_else(|| error(line, DiagnosticKind::Syntax, "Missing TIM block end"))?;
                cursor += after;
                if let Some(effect) = directive_permission(keyword) {
                    check(effect, self, line)?;
                }
                match keyword {
                    "!if" => {
                        if let Some(branch) =
                            self.select_branch(argument, nested, line, scope, depth)?
                        {
                            let returned =
                                self.execute(branch, scope, depth + 1, function, top_level)?;
                            if returned.is_some() {
                                return Ok(returned);
                            }
                        }
                    }
                    "!while" => {
                        while self.condition(argument, line, scope, depth)? {
                            self.charge(line, depth)?;
                            let returned =
                                self.execute(nested, scope, depth + 1, function, top_level)?;
                            if returned.is_some() {
                                return Ok(returned);
                            }
                        }
                    }
                    _ => return Err(unsupported(line)),
                }
            } else if Self::tim_assignment(&line.text) {
                self.assign(line, scope, depth, top_level)?;
            } else if keyword == "!return" && function {
                return Ok(Some((
                    self.expression(argument, line, scope, depth)?,
                    line.origin.clone(),
                )));
            } else {
                self.tim_command(line, scope, depth, function)?;
            }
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
        if let Some(Expr::Call(name, args)) = tim_expression::parse(&line.text) {
            if !function
                && self.procedure_names.contains(name)
                && !self.tim_functions.contains_key(name)
            {
                check(Effect::Macros, self, line)?;
                check(Effect::Expressions, self, line)?;
                let args = self.eval_arguments(&args, line, scope, depth)?;
                self.invoke_values(name, args, line.clone(), depth);
                return Ok(());
            }
            if name.starts_with('%') || self.tim_functions.contains_key(name) {
                check(Effect::Expressions, self, line)?;
                let args = self.eval_arguments(&args, line, scope, depth)?;
                if name.starts_with('%') {
                    self.builtin(name, &args, scope, line)?;
                    return Ok(());
                }
                let (value, definition) = self.function(name, args, line, depth)?;
                if !function {
                    let mut origin = definition;
                    origin.invocations = line.origin.invocations.clone();
                    origin.invocations.push(Invocation {
                        site: line.origin.authored.clone(),
                        definition: origin.authored.clone(),
                        includes: line.origin.includes.clone(),
                    });
                    self.generated(value.to_string(), origin, line, depth)?;
                }
                return Ok(());
            }
        }
        if function {
            let (keyword, argument) = block_directive(&line.text);
            if resource_directive(keyword) && !argument.is_empty() {
                let address = ResourceAddress::parse(keyword, argument, &line.origin.authored);
                check(resource_effect(address.target()), self, line)?;
            }
            return Err(unsupported(line));
        }
        let text = self.interpolate(line, scope, depth)?;
        self.generated(text, line.origin.clone(), line, depth)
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
        if text.contains(['\n', '\r']) {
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

    fn interpolate(&mut self, line: &BodyLine, scope: &Scope, depth: usize) -> TimResult<String> {
        let mut input = line.text.as_str();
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
            check(Effect::Expressions, self, line)?;
            let value = self.eval(&expr, line, scope, depth)?;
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
        } else {
            scope.insert(name.to_owned(), value);
        }
        Ok(())
    }

    fn select_branch<'b>(
        &mut self,
        condition: &str,
        body: &'b [BodyLine],
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
    ) -> TimResult<Option<&'b [BodyLine]>> {
        let mut take = self.condition(condition, line, scope, depth)?;
        let mut start = 0;
        let mut nested = Vec::new();
        let mut artwork = None;
        for (index, item) in body.iter().enumerate() {
            if crate::sprites::literal_line(&mut artwork, &item.text) {
                continue;
            }
            let (keyword, argument) = block_directive(&item.text);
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
            _ => Err(unsupported(line)),
        }
    }

    fn expression(
        &mut self,
        text: &str,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
    ) -> TimResult<Value> {
        check(Effect::Expressions, self, line)?;
        let expr = tim_expression::parse(text).ok_or_else(|| unsupported(line))?;
        self.eval(&expr, line, scope, depth)
    }

    fn eval(
        &mut self,
        expr: &Expr,
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
    ) -> TimResult<Value> {
        self.charge(line, depth)?;
        let value = match expr {
            Expr::Literal(value) => Ok(value.clone()),
            Expr::Variable(name) => self
                .get(name, scope)
                .cloned()
                .ok_or_else(|| unsupported(line)),
            Expr::Call(name, args) => {
                let args = self.eval_arguments(args, line, scope, depth)?;
                if name.starts_with('%') {
                    self.builtin(name, &args, scope, line)
                } else {
                    self.function(name, args, line, depth)
                        .map(|(value, _)| value)
                }
            }
            Expr::Binary(operator, left, right) => {
                let left = self.eval(left, line, scope, depth)?;
                if (*operator == "&&" && left == Value::Bool(false))
                    || (*operator == "||" && left == Value::Bool(true))
                {
                    return Ok(left);
                }
                let right = self.eval(right, line, scope, depth)?;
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
        args: &[Expr],
        line: &BodyLine,
        scope: &Scope,
        depth: usize,
    ) -> TimResult<Vec<Value>> {
        args.iter()
            .map(|arg| self.eval(arg, line, scope, depth))
            .collect()
    }

    fn function(
        &mut self,
        name: &str,
        arguments: Vec<Value>,
        site: &BodyLine,
        depth: usize,
    ) -> TimResult<(Value, Origin)> {
        self.charge(site, depth)?;
        let procedure = self
            .tim_functions
            .get(name)
            .and_then(|functions| {
                functions
                    .iter()
                    .find(|f| f.parameters.len() == arguments.len())
                    .or_else(|| functions.iter().find(|f| f.accepts(arguments.len())))
            })
            .cloned()
            .ok_or_else(|| unsupported(site))?;
        let mut scope = parameters(&procedure, arguments);
        let body = self.body_at_call(&procedure, site)?;
        self.execute(&body, &mut scope, depth + 1, true, false)?
            .ok_or_else(|| unsupported(site))
    }

    fn builtin(
        &mut self,
        name: &str,
        args: &[Value],
        scope: &Scope,
        line: &BodyLine,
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
        scope.get(name).or_else(|| self.tim_globals.get(name))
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
    let count = arguments.len();
    let mut scope: Scope = procedure
        .parameters
        .iter()
        .zip(arguments)
        .map(|(parameter, value)| (parameter.name.clone(), value))
        .collect();
    for parameter in &procedure.parameters[count..] {
        let value = match tim_expression::parse(parameter.default.as_ref().unwrap()).unwrap() {
            Expr::Literal(value) => value,
            Expr::Variable(name) => Value::Text(name.to_owned()),
            _ => unreachable!("only literal defaults are registered"),
        };
        scope.insert(parameter.name.clone(), value);
    }
    scope
}

fn block_contents<'a>(body: &'a [BodyLine], end: &str) -> Option<(&'a [BodyLine], usize)> {
    let mut nested = Vec::new();
    let mut artwork = None;
    for (index, line) in body.iter().enumerate() {
        if crate::sprites::literal_line(&mut artwork, &line.text) {
            continue;
        }
        let (keyword, _) = block_directive(&line.text);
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
