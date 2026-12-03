use crate::ast::name_token;

/// Stereotype portions and entity visibility use separate selector grammars.
pub(crate) enum Selector<'a> {
    Name(&'a str),
    Role(&'a str),
    Unlinked,
    Tag,
    Portion { target: &'a str, portion: &'a str },
    Unsupported,
}

impl<'a> Selector<'a> {
    pub fn parse(raw: &'a str, entity_only: bool) -> Self {
        let (target, portion) = raw.rsplit_once(char::is_whitespace).unwrap_or(("", raw));
        if !entity_only
            && [
                "stereotype",
                "stereotypes",
                "member",
                "members",
                "field",
                "fields",
                "method",
                "methods",
                "attribute",
                "attributes",
                "circle",
                "circles",
                "circled",
            ]
            .iter()
            .any(|keyword| portion.eq_ignore_ascii_case(keyword))
        {
            return Self::Portion {
                target: target.trim_end(),
                portion,
            };
        }
        if raw.eq_ignore_ascii_case("@unlinked") {
            Self::Unlinked
        } else if let Some(role) = role(raw) {
            Self::Role(role)
        } else if raw.starts_with('$') && !raw.contains(char::is_whitespace) {
            Self::Tag
        } else if !raw.contains(char::is_whitespace) {
            Self::Name(raw)
        } else {
            Self::Unsupported
        }
    }

    pub fn entity_matches(&self, name: &str, roles: &[String], linked: bool) -> bool {
        match self {
            Self::Name(pattern) => wildcard(pattern, name),
            Self::Role(pattern) => roles.iter().any(|role| wildcard(pattern, role)),
            Self::Unlinked => !linked,
            _ => false,
        }
    }
}

pub(crate) fn role(text: &str) -> Option<&str> {
    raw_role(text).map(str::trim)
}

pub(crate) fn raw_role(text: &str) -> Option<&str> {
    text.strip_prefix("<<")?.strip_suffix(">>")
}

pub(crate) fn portion_name(text: &str) -> Option<&str> {
    if text.starts_with('"') {
        let (name, tail) = name_token(text).ok()?;
        tail.is_empty().then_some(name)
    } else {
        (!text.is_empty()
            && text
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.')))
        .then_some(text)
    }
}

pub(crate) fn stereotype_portion(portion: &str) -> bool {
    portion.eq_ignore_ascii_case("stereotype") || portion.eq_ignore_ascii_case("stereotypes")
}

pub(crate) fn circle_portion(portion: &str) -> bool {
    ["circle", "circles", "circled"]
        .iter()
        .any(|keyword| portion.eq_ignore_ascii_case(keyword))
}

pub(crate) fn is_classifier_kind(text: &str, class: bool) -> bool {
    [
        "class",
        "object",
        "interface",
        "enum",
        "annotation",
        "abstract",
        "protocol",
        "struct",
        "exception",
        "metaclass",
        "stereotype",
    ]
    .iter()
    .any(|kind| text.eq_ignore_ascii_case(kind))
        || (class
            && ["record", "data"]
                .iter()
                .any(|kind| text.eq_ignore_ascii_case(kind)))
}

fn wildcard(pattern: &str, mut name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap();
    let Some(suffix) = parts.next_back() else {
        return name == first;
    };
    let Some(middle) = name
        .strip_prefix(first)
        .and_then(|name| name.strip_suffix(suffix))
    else {
        return false;
    };
    name = middle;
    for part in parts {
        let Some((_, rest)) = name.split_once(part) else {
            return false;
        };
        name = rest;
    }
    true
}

pub(crate) fn apply_label_rule(
    visible: &mut Vec<String>,
    authored: &[String],
    role: Option<&str>,
    show: bool,
) {
    if show {
        *visible = authored
            .iter()
            .filter(|label| {
                role.is_none_or(|role| label.as_str() == role) || visible.contains(label)
            })
            .cloned()
            .collect();
    } else {
        visible.retain(|label| role.is_some_and(|role| label != role));
    }
}
