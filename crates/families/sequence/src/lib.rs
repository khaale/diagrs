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

/// Position of a presentation note among a branch's direct events.
#[derive(Clone, Copy, Debug)]
pub struct NotePosition {
    pub branch: BranchId,
    pub before_event: usize,
}

/// Frontend preference for the default spacing around measured sequence text.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SequenceDensity {
    #[default]
    Standard,
    Compact,
}

/// Sequence view information supplied by a notation frontend.
#[derive(Clone, Debug, Default)]
pub struct Presentation {
    pub density: SequenceDensity,
    pub rich_participants:
        std::collections::BTreeMap<ParticipantId, diagrs_core::rich_text::RichDocument>,
    pub rich_events: std::collections::BTreeMap<EventId, diagrs_core::rich_text::RichDocument>,
    pub rich_branches: std::collections::BTreeMap<BranchId, diagrs_core::rich_text::RichDocument>,
    pub styles: Vec<diagrs_core::StyleProperty>,
    pub participants: std::collections::HashMap<ParticipantId, diagrs_core::ElementStyle>,
    pub document: diagrs_core::DocumentPresentation<ParticipantId>,
    pub box_style: diagrs_core::ElementStyle,
    pub participant_labels: std::collections::HashMap<ParticipantId, String>,
    pub message_background: Option<diagrs_core::Styled<[u8; 3]>>,
    pub event_labels: std::collections::HashMap<EventId, String>,
    pub branch_labels: std::collections::HashMap<BranchId, String>,
    pub hidden: std::collections::HashSet<ParticipantId>,
    pub note_positions: std::collections::BTreeMap<usize, NotePosition>,
    pub hide_stereotypes: bool,
    /// Repeat visible participant cards at the end of the interaction.
    pub show_footboxes: bool,
    pub stereotypes: std::collections::HashMap<ParticipantId, Vec<String>>,
}
