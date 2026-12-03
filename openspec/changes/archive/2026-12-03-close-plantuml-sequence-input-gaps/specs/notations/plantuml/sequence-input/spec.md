## ADDED Requirements

### Requirement: Sequence dividers and participant grouping variants

The frontend SHALL accept the pinned sequence divider tokens, supported nested participant boxes and compact box closing syntax. It SHALL retain divider origins and authored ordering, group membership and participant identity.

#### Scenario: Divider between interactions

- **WHEN** messages in one sequence are separated by a double or triple equals divider
- **THEN** the divider appears between the messages with its authored text, and it does not introduce a message or alter participant lifetimes

#### Scenario: Nested boxes and repeated participant

- **WHEN** Teoz input nests a box inside another box and an accepted repeated declaration names the same participant
- **THEN** the verified group bounds and participant display order follow the pinned behavior and messages keep the resolved participant identity
