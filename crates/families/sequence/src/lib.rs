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
    /// Relative order of presentation rows that share a semantic event index.
    pub order: usize,
}

/// A source-linked pause in the sequence presentation.
#[derive(Clone, Debug)]
pub struct Delay {
    pub position: NotePosition,
    pub label: Option<diagrs_core::rich_text::RichDocument>,
    pub origin: diagrs_core::Origin,
}

/// Frontend preference for the default spacing around measured sequence text.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SequenceDensity {
    #[default]
    Standard,
    Compact,
}

/// Requested position of a message's label along its existing route.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessageLabelAlignment {
    Absolute(diagrs_core::rich_text::TextAlign),
    First,
    Direction,
    ReverseDirection,
}

impl MessageLabelAlignment {
    pub(crate) fn lines(self) -> diagrs_core::rich_text::TextAlign {
        match self {
            Self::Absolute(alignment) => alignment,
            _ => diagrs_core::rich_text::TextAlign::Left,
        }
    }
}

/// Arrow configuration consulted by directional label styles.
#[derive(Clone, Copy, Debug, Default)]
pub struct MessageLabelDirection {
    pub reversed_definition: bool,
    pub heads_at_both_ends: bool,
}

/// Sequence view information supplied by a notation frontend.
#[derive(Clone, Debug, Default)]
pub struct Presentation {
    pub density: SequenceDensity,
    /// Default wrap width for messages between endpoints when the host supplies no override.
    pub message_wrap: Option<f64>,
    /// Reserve message labels across usable participant intervals.
    pub message_span_labels: bool,
    /// Use transparent, foreground fragment frames and bold guards by default.
    pub foreground_fragments: bool,
    /// Default alignment of lines inside a participant head or footbox.
    pub participant_line_alignment: diagrs_core::rich_text::TextAlign,
    /// Default alignment of lines inside a delay caption.
    pub delay_line_alignment: diagrs_core::rich_text::TextAlign,
    pub activation_colors:
        std::collections::BTreeMap<ActivationId, [Option<diagrs_core::Styled<[u8; 3]>>; 2]>,
    pub activation_color_opacities:
        std::collections::BTreeMap<ActivationId, [Option<diagrs_core::Styled<u8>>; 2]>,
    pub rich_participants:
        std::collections::BTreeMap<ParticipantId, diagrs_core::rich_text::RichDocument>,
    pub rich_events: std::collections::BTreeMap<EventId, diagrs_core::rich_text::RichDocument>,
    pub rich_branches: std::collections::BTreeMap<BranchId, diagrs_core::rich_text::RichDocument>,
    pub styles: Vec<diagrs_core::StyleProperty>,
    pub participants: std::collections::HashMap<ParticipantId, diagrs_core::ElementStyle>,
    pub document: diagrs_core::DocumentPresentation<ParticipantId>,
    /// Display boxes as enclosing frames instead of separate runs of direct members.
    pub nested_boxes: bool,
    pub box_fills: std::collections::BTreeMap<usize, diagrs_core::Styled<[u8; 3]>>,
    pub message_notes: std::collections::BTreeMap<usize, EventId>,
    /// Notes authored immediately after a fragment's closing command.
    pub fragment_notes: std::collections::BTreeMap<usize, EventId>,
    pub box_style: diagrs_core::ElementStyle,
    pub lifeline_style: diagrs_core::ElementStyle,
    pub lifeline_delay_style: diagrs_core::ElementStyle,
    pub activation_style: diagrs_core::ElementStyle,
    pub fragment_style: diagrs_core::ElementStyle,
    pub fragment_header_style: diagrs_core::ElementStyle,
    pub participant_labels: std::collections::HashMap<ParticipantId, String>,
    /// Default pattern for messages whose syntax selects a dashed shaft.
    pub message_pattern: Option<diagrs_core::DashPattern>,
    pub message_style: diagrs_core::ElementStyle,
    pub message_alignment: Option<diagrs_core::Styled<MessageLabelAlignment>>,
    pub message_label_directions: std::collections::BTreeMap<EventId, MessageLabelDirection>,
    pub message_overrides: std::collections::BTreeMap<EventId, diagrs_core::ElementStyle>,
    pub message_background: Option<diagrs_core::Styled<[u8; 3]>>,
    pub message_strokes: std::collections::BTreeMap<EventId, diagrs_core::Styled<[u8; 3]>>,
    pub message_stroke_opacity: std::collections::BTreeMap<EventId, diagrs_core::Styled<u8>>,
    pub event_labels: std::collections::HashMap<EventId, String>,
    pub branch_labels: std::collections::HashMap<BranchId, String>,
    pub hidden: std::collections::HashSet<ParticipantId>,
    pub fragment_titles: std::collections::BTreeMap<BranchId, String>,
    pub branch_fills: std::collections::BTreeMap<BranchId, diagrs_core::Styled<[u8; 3]>>,
    pub fragment_tab_fills: std::collections::BTreeMap<BranchId, diagrs_core::Styled<[u8; 3]>>,
    pub note_positions: std::collections::BTreeMap<usize, NotePosition>,
    pub delays: Vec<Delay>,
    pub hide_stereotypes: bool,
    /// Repeat visible participant cards at the end of the interaction.
    pub show_footboxes: bool,
    pub stereotypes: std::collections::HashMap<ParticipantId, Vec<String>>,
}
