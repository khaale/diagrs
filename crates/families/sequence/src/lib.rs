//! Notation-independent participants, interactions and branch queries.

mod model;
mod query;

pub use model::*;

#[cfg(feature = "presentation")]
pub mod presentation;

pub struct Sequence;

pub mod inspection;

impl diagrs_core::Family for Sequence {
    const KEY: &'static str = "diagrs.sequence";
    type Model = Model;

    fn model_projector() -> Option<diagrs_core::inspection::Projection<Model>> {
        use diagrs_core::inspection::{PayloadSchema, Projection};
        Some(Projection::new(
            PayloadSchema::built_in("urn:diagrs:sequence:1", "urn:diagrs:sequence:1")
                .expect("built-in schema URI"),
            inspection::project,
        ))
    }
}

/// Sequence view information supplied by a notation frontend.
#[derive(Clone, Debug, Default)]
pub struct Presentation {
    pub styles: Vec<diagrs_core::StyleProperty>,
    pub participants: std::collections::HashMap<ParticipantId, diagrs_core::ElementStyle>,
    pub document: diagrs_core::DocumentPresentation<ParticipantId>,
    pub participant_labels: std::collections::HashMap<ParticipantId, String>,
    pub event_labels: std::collections::HashMap<EventId, String>,
    pub branch_labels: std::collections::HashMap<BranchId, String>,
    pub hidden: std::collections::HashSet<ParticipantId>,
    pub hide_stereotypes: bool,
    pub stereotypes: std::collections::HashMap<ParticipantId, Vec<String>>,
}
