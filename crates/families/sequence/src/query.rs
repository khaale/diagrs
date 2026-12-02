use crate::{
    Branch, BranchId, Event, EventId, EventKind, Message, Model, Participant, ParticipantId,
};

impl Model {
    pub fn participants(&self) -> impl Iterator<Item = (ParticipantId, &Participant)> {
        self.participants
            .iter()
            .enumerate()
            .map(|(index, participant)| (ParticipantId(index), participant))
    }

    pub fn participants_in_display_order(
        &self,
    ) -> impl Iterator<Item = (ParticipantId, &Participant)> {
        (0..self.participants.len()).map(|index| {
            let id = self
                .participant_order
                .get(index)
                .copied()
                .unwrap_or(ParticipantId(index));
            (id, &self.participants[id.0])
        })
    }

    pub fn participant(&self, id: ParticipantId) -> Option<&Participant> {
        self.participants.get(id.0)
    }

    pub fn event(&self, id: EventId) -> Option<&Event> {
        self.events.get(id.0)
    }

    pub fn branch(&self, id: BranchId) -> Option<&Branch> {
        self.branches.get(id.0)
    }

    pub fn events_in(&self, branch: BranchId) -> impl Iterator<Item = (EventId, &Event)> {
        self.branch(branch)
            .into_iter()
            .flat_map(|branch| &branch.events)
            .filter_map(|&id| self.event(id).map(|event| (id, event)))
    }

    pub fn messages_in(
        &self,
        branch: BranchId,
    ) -> impl Iterator<Item = (EventId, &Message, &diagrs_core::Origin)> {
        self.events_in(branch)
            .filter_map(|(id, event)| match &event.kind {
                EventKind::Message(message) => Some((id, message, &event.origin)),
                _ => None,
            })
    }
}
