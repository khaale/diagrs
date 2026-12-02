use super::{Failure, Syntax, Unsupported};

#[derive(Debug)]
pub enum Command {
    Start {
        counter: Counter,
        step: Option<u32>,
        format: Option<Format>,
    },
    Stop,
    Resume {
        step: Option<u32>,
        format: Option<Format>,
    },
    Increment(Option<usize>),
}

#[derive(Clone, Debug)]
pub struct Counter {
    parts: Vec<i32>,
    separators: Vec<String>,
}

impl Counter {
    fn parse(start: &str) -> Option<Self> {
        let mut parts = Vec::new();
        let mut separators = Vec::new();
        let mut rest = start;
        loop {
            let end = rest
                .find(|ch: char| !ch.is_ascii_digit())
                .unwrap_or(rest.len());
            parts.push(rest[..end].parse().ok()?);
            rest = &rest[end..];
            if rest.is_empty() {
                return Some(Self { parts, separators });
            }
            let end = rest.find(|ch: char| ch.is_ascii_digit())?;
            let separator = &rest[..end];
            if separator
                .chars()
                .any(|ch| ch.is_alphanumeric() || ch.is_whitespace())
            {
                return None;
            }
            separators.push(separator.to_owned());
            rest = &rest[end..];
        }
    }

    pub fn scalar(&self) -> Option<i32> {
        self.separators.is_empty().then_some(self.parts[0])
    }

    pub fn text(&self) -> String {
        let mut result = self.parts[0].to_string();
        for (separator, part) in self.separators.iter().zip(&self.parts[1..]) {
            result.push_str(separator);
            result.push_str(&part.to_string());
        }
        result
    }

    fn increment(&mut self, position: Option<usize>) -> bool {
        let position = position.unwrap_or_else(|| self.parts.len().saturating_sub(2));
        let Some((part, following)) = self
            .parts
            .get_mut(position..)
            .and_then(|parts| parts.split_first_mut())
        else {
            return false;
        };
        *part = part.wrapping_add(1);
        following.fill(1);
        true
    }
}

#[derive(Clone, Debug)]
pub struct Format {
    pub pattern: String,
    prefix: String,
    suffix: String,
    width: usize,
    grouping: Option<usize>,
    decimals: usize,
    decimal_separator: bool,
    multiplier: i64,
}

impl Format {
    fn parse(pattern: &str) -> Option<Self> {
        // Integer counters use the decimal pattern's positive subpattern.
        // Unquoted affixes can contain Creole, e.g. <b>(000)</b>.
        let mut quoted = false;
        let mut chars = pattern.chars().peekable();
        let mut affixes = [String::new(), String::new()];
        let mut digits = String::new();
        let mut index = 0;
        let mut multiplier = 1;
        while let Some(ch) = chars.next() {
            if ch == '\'' && chars.next_if_eq(&'\'').is_none() {
                quoted = !quoted;
                continue;
            }
            if !quoted && matches!(ch, '0' | '#' | ',' | '.') {
                if index == 1 {
                    return None;
                }
                digits.push(ch);
                continue;
            }
            if !quoted && ch == ';' {
                // A custom negative subpattern is outside this bounded format.
                return None;
            }
            if !quoted && matches!(ch, 'E' | '¤') && !digits.is_empty() {
                return None;
            }
            if !digits.is_empty() {
                index = 1;
            }
            if !quoted && matches!(ch, '%' | '‰') {
                if multiplier != 1 {
                    return None;
                }
                multiplier = if ch == '%' { 100 } else { 1000 };
            }
            affixes[index].push(ch);
        }
        if quoted {
            return None;
        }
        let (integer, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
        let order = integer.replace(',', "");
        if order.trim_start_matches('#').chars().any(|ch| ch != '0')
            || fraction.trim_start_matches('0').chars().any(|ch| ch != '#')
        {
            return None;
        }
        let grouping = integer.rsplit_once(',').map(|(_, tail)| tail.len());
        if grouping == Some(0) {
            return None;
        }
        let [prefix, suffix] = affixes;
        Some(Self {
            pattern: pattern.to_owned(),
            prefix,
            suffix,
            width: order.bytes().filter(|&ch| ch == b'0').count(),
            grouping,
            decimals: fraction.bytes().take_while(|&ch| ch == b'0').count(),
            decimal_separator: digits.ends_with('.'),
            multiplier,
        })
    }

    fn format(&self, value: i32) -> String {
        let value = i64::from(value) * self.multiplier;
        let mut result = String::new();
        if value < 0 {
            result.push('-');
        }
        result.push_str(&self.prefix);
        let integer = format!("{:0width$}", value.abs(), width = self.width);
        for (index, ch) in integer.chars().enumerate() {
            if index > 0
                && self
                    .grouping
                    .is_some_and(|group| (integer.len() - index) % group == 0)
            {
                result.push(',');
            }
            result.push(ch);
        }
        if self.decimals > 0 || self.decimal_separator {
            result.push('.');
            result.extend(std::iter::repeat_n('0', self.decimals));
        }
        result.push_str(&self.suffix);
        result
    }
}

pub(super) fn parse(input: &str) -> Result<Command, Failure> {
    const INVALID: Failure = (Syntax, "Invalid autonumber syntax");
    let (args, format) = if let Some((args, quoted)) = input.split_once('"') {
        let format = quoted
            .strip_suffix('"')
            .filter(|text| !text.is_empty() && !text.contains('"'))
            .ok_or(INVALID)?;
        let parsed = Format::parse(format).ok_or((Unsupported, "Unsupported autonumber format"))?;
        (args.trim_end(), Some(parsed))
    } else {
        (input, None)
    };
    let mut args = args.split_whitespace();
    let first = args.next().unwrap_or_default();
    let step = |text: Option<&str>| {
        text.map(|value| {
            value
                .bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| value.parse::<i32>().ok())
                .flatten()
                .map(|value| value as u32)
                .ok_or(INVALID)
        })
        .transpose()
    };
    let command = match first.to_ascii_lowercase().as_str() {
        "stop" if format.is_none() => Command::Stop,
        "resume" => Command::Resume {
            step: step(args.next())?,
            format,
        },
        "inc" if format.is_none() => {
            let position = match args.next() {
                None => None,
                Some(letter) if letter.len() == 1 && letter.as_bytes()[0].is_ascii_alphabetic() => {
                    Some(usize::from(
                        letter.as_bytes()[0].to_ascii_lowercase() - b'a',
                    ))
                }
                _ => return Err(INVALID),
            };
            Command::Increment(position)
        }
        "" => Command::Start {
            counter: Counter::parse("1").unwrap(),
            step: None,
            format,
        },
        _ => Command::Start {
            counter: Counter::parse(first).ok_or(INVALID)?,
            step: step(args.next())?,
            format,
        },
    };
    if args.next().is_some() {
        return Err(INVALID);
    }
    Ok(command)
}

#[derive(Default)]
pub(crate) struct Numbering {
    counter: Option<Counter>,
    running: bool,
    step: u32,
    format: Option<Format>,
    last: String,
}

impl Numbering {
    pub fn apply(&mut self, command: &Command) -> bool {
        match command {
            Command::Start {
                counter,
                step,
                format,
            } => {
                self.counter = Some(counter.clone());
                self.running = true;
                self.step = step.unwrap_or(1);
                self.format.clone_from(format);
            }
            Command::Stop => self.running = false,
            Command::Resume { step, format } => {
                if self.counter.is_none() {
                    return false;
                }
                self.running = true;
                if let Some(step) = step {
                    self.step = *step;
                }
                if format.is_some() {
                    self.format.clone_from(format);
                }
            }
            Command::Increment(position) => {
                return self
                    .counter
                    .as_mut()
                    .is_some_and(|counter| counter.increment(*position));
            }
        }
        true
    }

    pub fn last(&self) -> &str {
        &self.last
    }

    pub fn next(&mut self) -> Option<String> {
        let counter = self.counter.as_mut().filter(|_| self.running)?;
        let text = match (counter.scalar(), &self.format) {
            (Some(value), Some(format)) => format.format(value),
            _ => format!("<b>{}</b>", counter.text()),
        };
        let minor = counter.parts.last_mut().unwrap();
        *minor = minor.wrapping_add(self.step as i32);
        self.last = text.replace("<b>", "").replace("</b>", "");
        Some(text)
    }
}
