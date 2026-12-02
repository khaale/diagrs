use diagrs_core::Origin;

/// An index scoped to one sequence model and its source block.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ParticipantId(pub usize);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EventId(pub usize);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BranchId(pub usize);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ParallelId(pub usize);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ActivationId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParticipantKind {
    Participant,
    Actor,
    Boundary,
    Control,
    Entity,
    Database,
    Collections,
    Queue,
}

#[derive(Clone, Debug)]
pub struct Participant {
    pub name: String,
    pub alias: Option<String>,
    pub kind: ParticipantKind,
    pub implicit: bool,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ParticipantBoxId(pub usize);

#[derive(Clone, Debug)]
pub struct ParticipantBox {
    pub label: String,
    pub parent: Option<ParticipantBoxId>,
    /// Direct members in display order. Descendants belong to their innermost box.
    pub members: Vec<ParticipantId>,
    pub origin: Origin,
    pub end: Option<Origin>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Endpoint {
    Participant(ParticipantId),
    External(Side),
}

impl Endpoint {
    pub fn participant(self) -> Option<ParticipantId> {
        match self {
            Self::Participant(id) => Some(id),
            Self::External(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineStyle {
    Solid,
    Dashed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrowHead {
    Filled,
    Open,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArrowMark {
    #[default]
    None,
    Filled,
    Open,
    Cross,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArrowPart {
    #[default]
    Full,
    Upper,
    Lower,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ArrowDetails {
    pub source: ArrowMark,
    pub bidirectional: bool,
    /// When absent, the target uses the message's ordinary arrowhead.
    pub target: Option<ArrowMark>,
    pub source_circle: bool,
    pub target_circle: bool,
    pub part: ArrowPart,
    pub short: bool,
    pub inclination: u32,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub source: Endpoint,
    pub target: Endpoint,
    pub label: Option<String>,
    pub line: LineStyle,
    pub head: ArrowHead,
    pub arrow_details: ArrowDetails,
    pub changes: Vec<ActivationChange>,
    pub parallel: Option<ParallelId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActivationKind {
    Start,
    End,
    Create,
    Destroy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActivationChange {
    pub participant: ParticipantId,
    pub kind: ActivationKind,
}

#[derive(Clone, Debug)]
pub struct Activation {
    pub participant: ParticipantId,
    pub start: EventId,
    /// An interval still active at the end of the interaction has no end event.
    pub end: Option<EventId>,
    /// Zero-based level of the participant's activation stack.
    pub depth: usize,
}

#[derive(Clone, Debug)]
pub struct Fragment {
    pub branches: Vec<BranchId>,
    pub end: Option<Origin>,
    /// Shares a start row with the preceding element in the same branch.
    pub parallel: bool,
}

/// The contents of an alternative fragment.
pub type Alternative = Fragment;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FragmentKind {
    Alternative,
    Optional,
    Loop,
    Group,
    Parallel,
    Parallel2,
    Break,
    Critical,
    Partition,
}

#[derive(Clone, Debug)]
pub enum EventKind {
    Message(Message),
    Activation(ActivationChange),
    Divider { label: String },
    Alternative(Alternative),
    Optional(Fragment),
    Loop(Fragment),
    Group(Fragment),
    Parallel(Fragment),
    Parallel2(Fragment),
    Break(Fragment),
    Critical(Fragment),
    Partition(Fragment),
}

impl EventKind {
    pub fn fragment(&self) -> Option<(FragmentKind, &Fragment)> {
        match self {
            Self::Alternative(fragment) => Some((FragmentKind::Alternative, fragment)),
            Self::Optional(fragment) => Some((FragmentKind::Optional, fragment)),
            Self::Loop(fragment) => Some((FragmentKind::Loop, fragment)),
            Self::Group(fragment) => Some((FragmentKind::Group, fragment)),
            Self::Parallel(fragment) => Some((FragmentKind::Parallel, fragment)),
            Self::Parallel2(fragment) => Some((FragmentKind::Parallel2, fragment)),
            Self::Break(fragment) => Some((FragmentKind::Break, fragment)),
            Self::Critical(fragment) => Some((FragmentKind::Critical, fragment)),
            Self::Partition(fragment) => Some((FragmentKind::Partition, fragment)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Event {
    pub branch: BranchId,
    pub kind: EventKind,
    pub origin: Origin,
}

#[derive(Clone, Debug, Default)]
pub struct Branch {
    pub label: Option<String>,
    /// Introduced by a fragment or separator. The root has no introducer.
    pub origin: Option<Origin>,
    /// Direct children in authored order. Nested branches belong to their fragment event.
    pub events: Vec<EventId>,
}

#[derive(Clone, Debug)]
pub struct ParallelGroup {
    pub branch: BranchId,
    /// The anchor followed by its ampersand-prefixed messages in authored order.
    pub events: Vec<EventId>,
}

/// A sequence interaction. IDs index the corresponding collections within this block.
#[derive(Clone, Debug)]
pub struct Model {
    pub participants: Vec<Participant>,
    pub events: Vec<Event>,
    pub branches: Vec<Branch>,
    pub activations: Vec<Activation>,
    pub parallel_groups: Vec<ParallelGroup>,
    /// Display permutation when different from participant identity order.
    pub participant_order: Vec<ParticipantId>,
    pub participant_boxes: Vec<ParticipantBox>,
}

impl Model {
    pub const ROOT: BranchId = BranchId(0);
}

impl Default for Model {
    fn default() -> Self {
        Self {
            participants: Vec::new(),
            events: Vec::new(),
            branches: vec![Branch::default()],
            activations: Vec::new(),
            parallel_groups: Vec::new(),
            participant_order: Vec::new(),
            participant_boxes: Vec::new(),
        }
    }
}
