use std::{collections::BTreeMap, ops::Range};

use diagrs_core::{Diagnostic, DiagnosticKind, EngineRequest, Origin, SourceSpan};
use diagrs_structural::{Direction, ElementId, ElementKind, Model, PackagePlacement};

use crate::ExpandedBlock;

pub(crate) enum Scope {
    Header,
    Package(usize),
    Body,
}

impl Scope {
    pub(crate) fn command(&mut self, text: &str, span: &SourceSpan) {
        let keyword = text.split_whitespace().next().unwrap_or_default();
        if matches!(self, Self::Header) && keyword.eq_ignore_ascii_case("!pragma") {
            return;
        }
        *self = if keyword.eq_ignore_ascii_case("package") && text.ends_with('{') {
            Self::Package(span.bytes().start)
        } else {
            Self::Body
        };
    }
}

#[derive(Clone, Default)]
pub(crate) struct Comments {
    selectors: Vec<SourceSpan>,
    hints: BTreeMap<usize, Vec<SourceSpan>>,
}

impl Comments {
    pub(crate) fn observe(
        &mut self,
        scope: &Scope,
        raw: &str,
        range: &Range<usize>,
        span: &SourceSpan,
    ) {
        // A scanner fragment from an inline, block, or joined comment cannot be a directive.
        let Some(comment) = raw.get(range.clone()).filter(|&text| text == raw.trim()) else {
            return;
        };
        let mut words = comment
            .strip_prefix('\'')
            .unwrap_or_default()
            .split_whitespace();
        if words.next() != Some("@diagrs") {
            return;
        }
        match (scope, words.next()) {
            (Scope::Header, Some("engine")) => self.selectors.push(span.clone()),
            (Scope::Package(opening), Some("tala")) => {
                self.hints.entry(*opening).or_default().push(span.clone());
            }
            _ => {}
        }
    }

    pub(crate) fn selector(
        &self,
        expanded: &ExpandedBlock,
    ) -> (Option<EngineRequest>, Vec<Diagnostic>) {
        let mut request = None;
        let mut diagnostics = Vec::new();
        for (index, span) in self.selectors.iter().enumerate() {
            let mut args = arguments(expanded, span);
            let name = args.next().filter(|_| args.next().is_none());
            match (index, name) {
                (0, Some(name)) => {
                    request = Some(EngineRequest {
                        name: name.into(),
                        origin: Origin::direct(span.clone()),
                    });
                }
                (0, None) => diagnostics.push(problem("Expected an engine name", span)),
                _ => diagnostics.push(problem("Repeated diagrs engine selector", span)),
            }
        }
        (request, diagnostics)
    }

    pub(crate) fn for_package<'a>(
        &'a self,
        expanded: &'a ExpandedBlock,
        declaration: &Origin,
    ) -> impl Iterator<Item = (Hint<'a>, &'a SourceSpan)> + use<'a> {
        self.hints
            .get(&declaration.authored.bytes().start)
            .filter(|_| {
                declaration.authored.path() == expanded.source.path()
                    && declaration.includes.is_empty()
                    && declaration.invocations.is_empty()
            })
            .into_iter()
            .flatten()
            .map(move |span| (Hint::parse(arguments(expanded, span)), span))
    }
}

fn arguments<'a>(expanded: &'a ExpandedBlock, span: &SourceSpan) -> impl Iterator<Item = &'a str> {
    expanded
        .authored_slice(span)
        .unwrap_or_default()
        .trim_start_matches('\'')
        .split_whitespace()
        .skip(2)
}

pub(crate) enum Hint<'a> {
    Near(&'a str),
    Direction(Direction),
    Position([i64; 2]),
    Invalid,
}

impl<'a> Hint<'a> {
    fn parse(mut args: impl Iterator<Item = &'a str>) -> Self {
        let hint = match args.next() {
            Some("near") => args.next().map(Self::Near),
            Some("direction") => match args.next() {
                Some("up") => Some(Self::Direction(Direction::Up)),
                Some("down") => Some(Self::Direction(Direction::Down)),
                Some("left") => Some(Self::Direction(Direction::Left)),
                Some("right") => Some(Self::Direction(Direction::Right)),
                _ => None,
            },
            Some("position") => args
                .next()
                .and_then(|value| coordinate(value, "left="))
                .zip(args.next().and_then(|value| coordinate(value, "top=")))
                .map(|(x, y)| Self::Position([x, y])),
            _ => None,
        };
        hint.filter(|_| args.next().is_none())
            .unwrap_or(Self::Invalid)
    }
}

fn coordinate(arg: &str, prefix: &str) -> Option<i64> {
    arg.strip_prefix(prefix)?.parse().ok()
}

pub(crate) fn problem(message: impl Into<String>, span: &SourceSpan) -> Diagnostic {
    Diagnostic::located(DiagnosticKind::Syntax, message, span.clone())
}

pub(crate) fn apply_hint<Id>(
    settings: &mut PackagePlacement<Id>,
    hint: Hint<'_>,
    span: &SourceSpan,
    resolve: impl FnOnce(&str) -> Result<Id, String>,
) -> Result<(), Diagnostic> {
    let origin = Origin::direct(span.clone());
    let duplicate = |property| problem(format!("Repeated TALA package {property} hint"), span);
    match hint {
        Hint::Near(name) => {
            if settings.near.is_some() {
                return Err(duplicate("near"));
            }
            let target = resolve(name).map_err(|why| problem(why, span))?;
            settings.near = Some(diagrs_core::Styled {
                value: target,
                origin,
            });
        }
        Hint::Direction(value) => {
            if settings.direction.is_some() {
                return Err(duplicate("direction"));
            }
            settings.direction = Some(diagrs_core::Styled { value, origin });
        }
        Hint::Position(value) => {
            if settings.position.is_some() {
                return Err(duplicate("position"));
            }
            settings.position = Some(diagrs_core::Styled { value, origin });
        }
        Hint::Invalid => return Err(problem("Malformed TALA package hint", span)),
    }
    Ok(())
}

pub(crate) fn resolve_component_package(
    model: &Model,
    subject: ElementId,
    name: &str,
) -> Result<ElementId, String> {
    let mut scope = model.element(subject).and_then(|element| element.parent);
    loop {
        let mut matches = model.elements().iter().filter(|element| {
            element.parent == scope
                && element.kind == ElementKind::Package
                && element.alias.as_deref().unwrap_or(&element.name) == name
        });
        if let Some(target) = matches.next() {
            return if matches.next().is_some() {
                Err(format!("Ambiguous TALA package target {name}"))
            } else if target.id == subject {
                Err(format!("TALA package cannot be near itself ({name})"))
            } else {
                Ok(target.id)
            };
        }
        match scope {
            Some(id) => scope = model.element(id).and_then(|element| element.parent),
            None => break,
        }
    }
    let mut matches = model.elements().iter().filter(|element| {
        element.kind == ElementKind::Package
            && element.alias.as_deref().unwrap_or(&element.name) == name
    });
    let target = matches
        .next()
        .ok_or_else(|| format!("Unknown TALA package target {name}"))?;
    if matches.next().is_some() {
        return Err(format!("Ambiguous TALA package target {name}"));
    }
    Ok(target.id)
}
