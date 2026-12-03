use std::collections::HashMap;

use diagrs_core::{ElementStyle, Origin, SourceFile, StyleProperty, Styled};
use diagrs_data::{Data, RowHighlight, RowInk, ValueId, ValueKind};

use super::MAX_DATA_DEPTH;
use crate::styles;

pub(super) const PREFIX: &str = "#highlight ";

#[derive(Default)]
pub(super) struct Paths<'a> {
    children: HashMap<&'a str, Paths<'a>>,
    directive: Option<Directive<'a>>,
}

struct Directive<'a> {
    origin: Origin,
    role: Option<&'a str>,
}

impl<'a> Paths<'a> {
    pub(super) fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    pub(super) fn add(&mut self, line: &'a str, source: &SourceFile, offset: usize) {
        let line = line.trim_end_matches(['\r', '\n']);
        let Some(path) = line.strip_prefix(PREFIX) else {
            return;
        };
        let trim = |ch| ch <= ' ';
        let (path, role) = match path.trim_matches(trim).split_once("<<") {
            Some((path, role)) => {
                let Some(role) = role.strip_suffix(">>").map(|role| role.trim_matches(trim)) else {
                    return;
                };
                (path, Some(role))
            }
            None => (path, None),
        };
        let path = path.trim_matches(trim).trim_end_matches('/');
        if path.is_empty() || path.contains(['<', '>']) || path.split('/').count() >= MAX_DATA_DEPTH
        {
            return;
        }
        let mut node = self;
        for segment in path.split('/') {
            let segment = segment.trim_matches(trim);
            let quotes = ['"', '“', '”', '«', '»'];
            let segment = segment
                .strip_prefix(quotes)
                .and_then(|value| value.strip_suffix(quotes))
                .unwrap_or(segment);
            node = node.children.entry(segment).or_default();
        }
        node.directive.get_or_insert_with(|| Directive {
            origin: Origin::direct(source.span(offset..offset + line.len()).unwrap()),
            role,
        });
    }

    pub(super) fn resolve(
        &self,
        data: &Data,
        rules: &[StyleProperty],
        diagram: &str,
    ) -> HashMap<ValueId, RowHighlight> {
        let mut rows = HashMap::new();
        let mut styles_by_role = HashMap::new();
        self.select(data, data.root, &mut |id, directive| {
            let (key, value) = styles_by_role.entry(directive.role).or_insert_with(|| {
                let roles: Vec<_> = directive.role.into_iter().map(str::to_owned).collect();
                (
                    styles::resolve(rules, diagram, "node header highlight", &roles),
                    styles::resolve(rules, diagram, "node highlight", &roles),
                )
            });
            rows.insert(id, directive.paint(key, value));
        });
        rows
    }

    fn select(&self, data: &Data, id: ValueId, selected: &mut impl FnMut(ValueId, &Directive<'a>)) {
        if let Some(directive) = &self.directive {
            selected(id, directive);
        }
        if self.is_empty() {
            return;
        }
        let mut visit = |key: &str, child| {
            if let Some(path) = self.children.get(key) {
                path.select(data, child, selected);
            }
        };
        match &data.values[id.0].kind {
            ValueKind::Object(members) => {
                for member in members {
                    visit(&member.key, member.value);
                }
            }
            ValueKind::Array(items) => {
                for (index, &child) in items.iter().enumerate() {
                    visit(&index.to_string(), child);
                }
            }
            _ => {}
        }
    }
}

impl Directive<'_> {
    fn paint(&self, key: &ElementStyle, value: &ElementStyle) -> RowHighlight {
        let ink = |style: &ElementStyle| RowInk {
            color: style.text.clone(),
            opacity: style.text_opacity.clone(),
        };
        RowHighlight {
            origin: self.origin.clone(),
            fill: value.fill.clone().unwrap_or_else(|| Styled {
                value: [0xcc, 0xff, 0x02],
                origin: self.origin.clone(),
            }),
            fill_opacity: value.fill_opacity.clone(),
            key_ink: ink(key),
            value_ink: ink(value),
        }
    }
}
