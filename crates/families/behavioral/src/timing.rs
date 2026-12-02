//! Lifelines and timed changes or communications.

use diagrs_core::{
    inspection::{origin, PayloadSchema, Projection},
    Family, Origin,
};
use serde_json::json;

#[cfg(feature = "timing-presentation")]
pub mod presentation;

pub struct Timing;

impl Family for Timing {
    const KEY: &'static str = "diagrs.timing";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(Projection::new(
            PayloadSchema::built_in_v2("urn:diagrs:timing:1").expect("built-in schema URI"),
            |model, _| {
                let lifelines: Vec<_> = model.lifelines.iter().map(|lifeline| json!({
                    "name": lifeline.name, "alias": lifeline.alias, "origin": origin(&lifeline.origin),
                })).collect();
                let events: Vec<_> = model
                    .events
                    .iter()
                    .map(|event| {
                        let fact = match &event.kind {
                            EventKind::Change { lifeline, state } => json!({
                                "kind": "change", "lifeline": lifeline.0, "state": state,
                            }),
                            EventKind::Message { from, to, label } => json!({
                                "kind": "message", "from": from.0, "to": to.0, "label": label,
                            }),
                        };
                        json!({"time": event.time.0, "time_origin": origin(&event.time_origin),
                        "origin": origin(&event.origin), "fact": fact})
                    })
                    .collect();
                json!({"kind": "timing", "lifelines": lifelines, "events": events})
            },
        ))
    }
}

/// Source-authored timing presentation, independent of tick and lifeline facts.
#[derive(Clone, Debug, Default)]
pub struct Presentation {
    pub uml: diagrs_core::UmlPresentation,
    pub frame: diagrs_core::ElementStyle,
    pub timeline: diagrs_core::ElementStyle,
    pub timegrid: diagrs_core::ElementStyle,
    /// Annotation indexes mapped to time cursors captured in authored order.
    pub note_times: std::collections::BTreeMap<usize, Time>,
}

impl Presentation {
    /// Whether this diagram supplies presentation beyond ordinary typed UML labels.
    pub fn has_frame_or_ruler_style(&self) -> bool {
        has_stroke(&self.frame)
            || has_stroke(&self.timeline)
            || self.timeline.font_size.is_some()
            || self.timeline.font_name.is_some()
            || self.timeline.font_emphasis.is_some()
            || self.timeline.text.is_some()
            || self.timegrid.stroke.is_some()
            || self.timegrid.has_transparent_stroke()
    }
}

pub(crate) fn has_stroke(style: &diagrs_core::ElementStyle) -> bool {
    style.stroke.is_some()
        || style.stroke_width.is_some()
        || style.dash.is_some()
        || style.has_transparent_stroke()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LifelineId(pub usize);

/// Integer ticks in the model's time domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time(pub i64);

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LifelineKind {
    Robust,
    Concise,
}

#[derive(Clone, Debug)]
pub struct Lifeline {
    pub kind: LifelineKind,
    pub name: String,
    pub alias: String,
    pub origin: Origin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    Change {
        lifeline: LifelineId,
        state: String,
    },
    Message {
        from: LifelineId,
        to: LifelineId,
        label: Option<String>,
    },
}

#[derive(Clone, Debug)]
pub struct Event {
    pub time: Time,
    pub time_origin: Origin,
    pub kind: EventKind,
    pub origin: Origin,
}

/// Lifeline IDs index the inventory. Events sort by time, then authored order.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub lifelines: Vec<Lifeline>,
    pub events: Vec<Event>,
}

impl Model {
    pub fn changes(&self, id: LifelineId) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(
            move |event| matches!(event.kind, EventKind::Change { lifeline, .. } if lifeline == id),
        )
    }
}
