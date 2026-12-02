use std::{fmt, rc::Rc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Value {
    Bool(bool),
    Int(i64),
    Text(String),
    List(Rc<[Value]>),
}

impl fmt::Display for Value {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(value) => value.fmt(out),
            Self::Int(value) => value.fmt(out),
            Self::Text(value) => value.fmt(out),
            Self::List(values) => {
                out.write_str("[")?;
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        out.write_str(",")?;
                    }
                    match value {
                        Self::Text(value) => serde_json::to_string(value)
                            .map_err(|_| fmt::Error)?
                            .fmt(out)?,
                        value => value.fmt(out)?,
                    }
                }
                out.write_str("]")
            }
        }
    }
}

pub(super) struct Argument<'a, T> {
    pub name: Option<&'a str>,
    pub value: T,
}

pub(super) enum Expr<'a> {
    Literal(Value),
    Variable(&'a str),
    List(Vec<Value>),
    Call(&'a str, Vec<Argument<'a, Expr<'a>>>),
    Binary(&'a str, Box<Expr<'a>>, Box<Expr<'a>>),
}

pub(super) fn parse(text: &str) -> Option<Expr<'_>> {
    let (expr, tail) = Parser::new(text).parse(1, 0)?;
    tail.trim().is_empty().then_some(expr)
}

/// Reads a variable or call at the start of a command fragment.
pub(super) fn reference(text: &str) -> Option<(Expr<'_>, &str)> {
    let mut parser = Parser::new(text);
    let expr = parser.atom(0)?;
    matches!(expr, Expr::Variable(_) | Expr::Call(_, _)).then_some((expr, parser.rest))
}

struct Parser<'a> {
    rest: &'a str,
    remaining: usize,
}

impl<'a> Parser<'a> {
    fn new(rest: &'a str) -> Self {
        Self {
            rest,
            remaining: 128,
        }
    }

    fn parse(&mut self, min: u8, depth: usize) -> Option<(Expr<'a>, &'a str)> {
        let mut left = self.atom(depth)?;
        loop {
            let rest = self.rest.trim_start();
            let Some((operator, precedence)) = [
                ("||", 1),
                ("&&", 2),
                ("==", 3),
                ("!=", 3),
                ("<=", 3),
                (">=", 3),
                ("<", 3),
                (">", 3),
                ("+", 4),
                ("-", 4),
                ("*", 5),
                ("/", 5),
            ]
            .into_iter()
            .find(|(op, _)| rest.starts_with(op)) else {
                break;
            };
            if precedence < min {
                break;
            }
            self.rest = &rest[operator.len()..];
            let (right, _) = self.parse(precedence + 1, depth + 1)?;
            left = Expr::Binary(operator, Box::new(left), Box::new(right));
        }
        Some((left, self.rest))
    }

    fn atom(&mut self, depth: usize) -> Option<Expr<'a>> {
        if depth >= 32 || self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let input = self.rest.trim_start();
        let first = input.chars().next()?;
        if first == '(' {
            self.rest = &input[1..];
            let (expr, tail) = self.parse(1, depth + 1)?;
            self.rest = tail.trim_start().strip_prefix(')')?;
            return Some(expr);
        }
        if first == '[' {
            self.rest = &input[1..];
            let mut items = Vec::new();
            if let Some(tail) = self.rest.trim_start().strip_prefix(']') {
                self.rest = tail;
                return Some(Expr::List(items));
            }
            loop {
                let input = self.rest.trim_start();
                let first = input.chars().next()?;
                if !matches!(first, '"' | '-' | '0'..='9') || self.remaining == 0 {
                    return None;
                }
                self.remaining -= 1;
                // This loop profile uses JSON strings and signed integers.
                let mut values =
                    serde_json::Deserializer::from_str(input).into_iter::<serde_json::Value>();
                let value = match values.next()?.ok()? {
                    serde_json::Value::Number(value) => Value::Int(value.as_i64()?),
                    serde_json::Value::String(value) => Value::Text(value),
                    _ => return None,
                };
                items.push(value);
                let tail = input[values.byte_offset()..].trim_start();
                if let Some(tail) = tail.strip_prefix(']') {
                    self.rest = tail;
                    return Some(Expr::List(items));
                }
                self.rest = tail.strip_prefix(',')?;
            }
        }
        if matches!(first, '\'' | '"') {
            let (text, rest) = input[1..].split_once(first)?;
            self.rest = rest;
            return Some(Expr::Literal(Value::Text(text.to_owned())));
        }
        if first.is_ascii_digit() || first == '-' {
            let end = input[1..]
                .find(|ch: char| !ch.is_ascii_digit())
                .map_or(input.len(), |index| index + 1);
            let value = input[..end].parse().ok()?;
            self.rest = &input[end..];
            return Some(Expr::Literal(Value::Int(value)));
        }
        let name_start = usize::from(matches!(first, '$' | '%'));
        let name_len = input[name_start..]
            .find(|ch: char| !ch.is_alphanumeric() && ch != '_')
            .unwrap_or(input.len() - name_start);
        if name_len == 0 {
            return None;
        }
        let end = name_start + name_len;
        let name = &input[..end];
        self.rest = &input[end..];
        if let Some(tail) = self.rest.trim_start().strip_prefix('(') {
            self.rest = tail;
            let mut args = Vec::new();
            if let Some(tail) = self.rest.trim_start().strip_prefix(')') {
                self.rest = tail;
                return Some(Expr::Call(name, args));
            }
            loop {
                let argument_name = named_argument(self.rest).map(|(name, tail)| {
                    self.rest = tail;
                    name
                });
                let (value, tail) = self.parse(1, depth + 1)?;
                args.push(Argument {
                    name: argument_name,
                    value,
                });
                let tail = tail.trim_start();
                if let Some(tail) = tail.strip_prefix(')') {
                    self.rest = tail;
                    return Some(Expr::Call(name, args));
                }
                self.rest = tail.strip_prefix(',')?;
            }
        }
        match name {
            "true" => Some(Expr::Literal(Value::Bool(true))),
            "false" => Some(Expr::Literal(Value::Bool(false))),
            _ if first != '%' => Some(Expr::Variable(name)),
            _ => None,
        }
    }
}

pub(super) fn named_argument(text: &str) -> Option<(&str, &str)> {
    let (name, value) = text.split_once('=')?;
    let name = name.trim();
    (variable(name) && !value.starts_with('=')).then_some((name, value.trim_start()))
}

pub(super) fn variable(word: &str) -> bool {
    word.strip_prefix('$').is_some_and(|name| {
        !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
    })
}
