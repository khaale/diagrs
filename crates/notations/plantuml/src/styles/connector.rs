use diagrs_core::{ConnectorTrack, DashPattern, ElementStyle, Origin, StrokeColor, Styled};

#[derive(Debug, Default)]
pub struct ConnectorStyle {
    pub color: Option<StrokeColor>,
    parallel_colors: Vec<StrokeColor>,
    activity_tracks: Vec<(ConnectorTrack, Option<u8>)>,
    nonvisual_modifier: bool,
    no_rank: bool,
    dash: Option<Option<DashPattern>>,
    width: Option<f64>,
    pub hidden: bool,
    authored_width: bool,
    has_width_modifier: bool,
    plain: bool,
    bold: bool,
    specific_stroke: bool,
}

impl ConnectorStyle {
    pub fn parse(modifiers: &str, sequence: bool) -> Option<Self> {
        Self::parse_groups(modifiers, sequence, false)
    }

    pub fn parse_description(modifiers: &str) -> Option<Self> {
        Self::parse_groups(modifiers, false, true)
    }

    fn parse_groups(modifiers: &str, sequence: bool, parallel: bool) -> Option<Self> {
        let mut style = Self::default();
        for (index, group) in modifiers.split(';').enumerate() {
            if index > 0 && !parallel {
                return None;
            }
            let mut color = None;
            for modifier in group.split(',') {
                match modifier.to_ascii_lowercase().as_str() {
                    "plain" if !sequence => style.plain = true,
                    "dashed" | "dotted" if sequence => {
                        style.dash = Some(Some(DashPattern::SEQUENCE))
                    }
                    "dashed" | "dotted" => {
                        let dash = if modifier.eq_ignore_ascii_case("dotted") {
                            DashPattern::DOTTED
                        } else {
                            DashPattern::DASHED
                        };
                        style.bold = false;
                        style.authored_width = false;
                        style.dash = Some(Some(dash));
                        style.width = Some(1.0);
                    }
                    "bold" if sequence => {}
                    "bold" => {
                        style.bold = true;
                        style.authored_width = false;
                        style.dash = Some(None);
                        style.width = Some(2.0);
                    }
                    "hidden" => style.hidden = true,
                    "norank" if !sequence => style.no_rank = true,
                    "single" | "node" if !sequence => style.nonvisual_modifier = true,
                    value if value.starts_with('#') => color = Some(super::stroke_color(value)?),
                    width if !sequence && width.starts_with("thickness=") => {
                        style.authored_width = true;
                        style.has_width_modifier = true;
                        let width = width[10..].parse::<u16>().ok()?.into();
                        if !style.bold {
                            style.width = Some(width);
                        }
                    }
                    _ => return None,
                }
            }
            if index == 0 {
                style.color = color;
            } else if let Some(color) = color {
                style.parallel_colors.push(color);
            }
        }
        if style.authored_width {
            style.dash.get_or_insert(None);
        }
        Some(style)
    }

    /// Keep the arrow tokenizer's shaft separate from presentation modifiers.
    pub fn from_token(token: &str, periods: Option<DashPattern>) -> Option<(String, Self)> {
        Self::parse_token(token, periods, |value| Self::parse(value, false))
    }

    pub fn from_activity_token(token: &str) -> Option<(String, Self)> {
        Self::parse_token(token, None, |value| {
            let count = value.split(';').count();
            if count == 1 {
                let mut style = Self::parse(value, false)?;
                style.current_activity()?;
                return Some(style);
            }
            let mut tracks = Vec::with_capacity(count);
            for group in value.split(';') {
                let mut style = Self::parse(group, false)?;
                style.current_activity()?;
                tracks.push((
                    ConnectorTrack {
                        color: style.color.map(|color| color.rgb),
                        dash: style.dash,
                        width: style.width.filter(|_| style.dash.flatten().is_none()),
                        hidden: style.hidden,
                    },
                    style.color.and_then(|color| color.opacity),
                ));
            }
            Some(Self {
                hidden: tracks.iter().all(|(track, _)| track.hidden),
                activity_tracks: tracks,
                ..Self::default()
            })
        })
    }

    pub fn from_description_token(token: &str) -> Option<(String, Self)> {
        Self::parse_token(token, None, Self::parse_description)
    }

    fn parse_token(
        token: &str,
        periods: Option<DashPattern>,
        parse: impl FnOnce(&str) -> Option<Self>,
    ) -> Option<(String, Self)> {
        let mut bare = String::new();
        let mut remainder = token;
        let mut modifiers = Vec::new();
        while let Some((before, after)) = remainder.split_once('[') {
            let (body, after) = after.split_once(']')?;
            bare.push_str(before);
            modifiers.push(body);
            remainder = after;
        }
        bare.push_str(remainder);
        let mut style = if modifiers.is_empty() {
            Self::default()
        } else {
            parse(&modifiers.join(","))?
        };
        if let Some(pattern) = periods.filter(|_| bare.contains('.')) {
            if !style.bold && style.dash.flatten().is_none() {
                style.dash = Some(Some(pattern));
                style.width.get_or_insert(1.0);
            }
        }
        Some((bare, style))
    }

    pub fn punctuation(&mut self, shaft: &str) {
        if self.bold || self.dash.flatten().is_some() {
            return;
        }
        let (dash, width) = if shaft.contains('.') {
            (Some(DashPattern::DASHED), 1.0)
        } else if shaft.contains('~') {
            (Some(DashPattern::DOTTED), 1.0)
        } else if shaft.contains('=') {
            (None, 2.0)
        } else {
            return;
        };
        self.dash = Some(dash);
        if dash.is_some() {
            self.width.get_or_insert(width);
        } else {
            self.width = Some(width);
        }
    }

    pub fn trailing_color(&mut self, tail: &str) -> Option<()> {
        let tail = tail.strip_prefix('#')?;
        for field in tail.split(';') {
            let (role, value) = field.split_once(':').unwrap_or((field, ""));
            match role.to_ascii_lowercase().as_str() {
                "line" => self.color = Some(super::stroke_color(value)?),
                "line.dashed" | "line.dotted" | "line.bold" => {
                    if !value.is_empty() {
                        self.color = Some(super::stroke_color(value)?);
                    }
                    let local = Self::parse(role.split_once('.')?.1, false)?;
                    self.dash = local.dash;
                    self.width = local.width;
                    self.specific_stroke = true;
                }
                _ if value.is_empty() => self.color = Some(super::stroke_color(role)?),
                _ => return None,
            }
        }
        Some(())
    }

    pub fn has_overrides(&self) -> bool {
        self.color.is_some()
            || self.dash.is_some()
            || self.width.is_some()
            || self.hidden
            || self.no_rank
            || !self.parallel_colors.is_empty()
            || !self.activity_tracks.is_empty()
    }

    pub fn current_activity(&mut self) -> Option<()> {
        if self.plain || self.has_width_modifier || self.nonvisual_modifier || self.no_rank {
            return None;
        }
        if self.dash.flatten().is_some() {
            self.width = Some(1.5);
        }
        Some(())
    }

    pub fn apply_structural(
        &self,
        style: &mut ElementStyle,
        legacy: &ElementStyle,
        origin: &Origin,
    ) {
        self.apply(style, origin);
        if self.authored_width || self.specific_stroke || self.dash.is_none() {
            return;
        }

        // Explicit structural link types use the legacy arrow stroke. A
        // legacy thickness by itself preserves the link type's pattern.
        if let Some(pattern) = &legacy.dash {
            style.dash = Some(pattern.clone());
            style.stroke_width.clone_from(&legacy.stroke_width);
        } else if self.dash.flatten().is_some() && legacy.stroke_width.is_some() {
            style.stroke_width.clone_from(&legacy.stroke_width);
        }
    }

    pub fn apply(&self, style: &mut ElementStyle, origin: &Origin) {
        if let Some(value) = self.color {
            let color = Styled {
                value: value.rgb,
                origin: origin.clone(),
            };
            let opacity = value.opacity.map(|value| Styled {
                value,
                origin: origin.clone(),
            });
            style.stroke = Some(color.clone());
            style.transparent_stroke = None;
            style.stroke_opacity = opacity.clone();
            style.head_color = Some(color);
            style.transparent_head = None;
            style.head_opacity = opacity;
        }
        if !self.parallel_colors.is_empty() {
            style.parallel_colors = Some(Styled {
                value: self.parallel_colors.iter().map(|color| color.rgb).collect(),
                origin: origin.clone(),
            });
            style.parallel_opacities = Some(Styled {
                value: self
                    .parallel_colors
                    .iter()
                    .map(|color| color.opacity)
                    .collect(),
                origin: origin.clone(),
            });
        }
        if !self.activity_tracks.is_empty() {
            let (tracks, opacities) = self.activity_tracks.iter().copied().unzip();
            style.activity_tracks = Some(Styled {
                value: tracks,
                origin: origin.clone(),
            });
            style.activity_track_opacities = Some(Styled {
                value: opacities,
                origin: origin.clone(),
            });
        }
        if let Some(value) = self.dash {
            style.dash = Some(Styled {
                value,
                origin: origin.clone(),
            });
        }
        if let Some(value) = self.width {
            style.stroke_width = Some(Styled {
                value,
                origin: origin.clone(),
            });
        }
        if self.no_rank {
            style.no_rank = Some(Styled {
                value: true,
                origin: origin.clone(),
            });
        }
        if self.hidden {
            style.hidden = Some(Styled {
                value: true,
                origin: origin.clone(),
            });
        }
    }
}

/// A trailing color can precede an optional relation label.
pub(crate) fn split_suffix(tail: &str) -> (Option<&str>, &str) {
    if !tail.starts_with('#') {
        return (None, tail);
    }
    let end = tail.find(char::is_whitespace).unwrap_or(tail.len());
    let token = &tail[..end];
    let end = token.split_once(':').map_or(end, |(prefix, _)| {
        let role = prefix
            .trim_start_matches('#')
            .rsplit(';')
            .next()
            .unwrap_or(prefix);
        if role.eq_ignore_ascii_case("line") || role.to_ascii_lowercase().starts_with("line.") {
            end
        } else {
            prefix.len()
        }
    });
    (Some(&tail[..end]), tail[end..].trim_start())
}

pub(crate) fn token(input: &str) -> (&str, &str) {
    connector_token(input, TokenKind::Plain)
}

pub(crate) fn directional_token(input: &str) -> (&str, &str) {
    connector_token(input, TokenKind::Directional)
}

pub(crate) fn state_token(input: &str) -> (&str, &str) {
    connector_token(input, TokenKind::State)
}

pub(crate) fn class_token(input: &str) -> (&str, &str) {
    connector_token(input, TokenKind::Class)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Plain,
    Directional,
    State,
    Class,
}

fn connector_token(input: &str, kind: TokenKind) -> (&str, &str) {
    let class_ends = kind == TokenKind::Class;
    let state_ends = kind == TokenKind::State;
    let mut bracket = false;
    let mut direction_end = 0;
    let end = input
        .char_indices()
        .find_map(|(index, ch)| {
            match ch {
                '[' if !bracket
                    && (input[..index].ends_with(['-', '.', '~', '='])
                        || (direction_end != 0 && index == direction_end)) =>
                {
                    bracket = true;
                }
                ']' if bracket => bracket = false,
                '<' | '>' | '|' | '-' | '.' | '~' | '=' => {}
                _ if bracket => {}
                '*' | '{' | '}' if class_ends => {}
                'o' if class_ends
                    && (input[index + 1..].starts_with(['{', '|', '-', '.', '='])
                        || input[index + 1..].starts_with(char::is_whitespace)) => {}
                _ if index < direction_end => {}
                _ if kind != TokenKind::Plain
                    && ch.is_ascii_alphabetic()
                    && (input[..index].ends_with(['-', '.', '~', '=', ']'])
                        || state_ends && &input[..index] == "<") =>
                {
                    let suffix =
                        input[index..].trim_start_matches(|c: char| c.is_ascii_alphabetic());
                    if !(suffix.starts_with(['-', '.', '~', '=', '['])
                        || state_ends && suffix.starts_with('>')
                        || class_ends && suffix.starts_with(['{', '}']))
                    {
                        return Some(index);
                    }
                    direction_end = input.len() - suffix.len();
                }
                _ => return Some(index),
            }
            None
        })
        .unwrap_or(input.len());
    (&input[..end], input[end..].trim_start())
}
