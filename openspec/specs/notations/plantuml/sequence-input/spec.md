# notations/plantuml/sequence-input Specification

## Purpose
Expose PlantUML sequence commands and lower their source-specific semantics into the shared interaction model.

## Requirements

### Requirement: Sequence input through the public frontend

The PlantUML frontend SHALL recognize a supported sequence block from its expanded commands, expose typed nodes for participants, messages, activation changes and alternative branches, and preserve the source origins of those commands. A message between two named, undeclared participants SHALL introduce participant identities that later messages can reuse.

#### Scenario: Source-only sequence

- **WHEN** a caller submits a complete PlantUML block containing only `Client -> Billing : pay`
- **THEN** the frontend identifies a sequence diagram, exposes the original arrow token and source range, and returns two participants and one labeled message through the sequence model.

#### Scenario: Teoz parallel marker

- **WHEN** a sequence block uses `!pragma teoz true` and prefixes a supported second message with `&`
- **THEN** the AST retains the directive, marker and their spans, and the model identifies the two parallel events before any engine is selected.

#### Scenario: Mixed-family source via the analysis facade

- **WHEN** a caller analyzes a file with one component block and one sequence block using both analysis families with presentation disabled
- **THEN** each result identifies its own family, block, typed model, completeness and diagnostics. Reusing an alias in both blocks preserves the two distinct identities.

### Requirement: Sequence numbering, combined fragments and message grammar

The frontend SHALL accept the pinned sequence message numbering, combined fragment, arrow and lifetime forms in the reviewed inventory. It SHALL preserve message direction, authored text and ranges, typed branch structure and lifetime events through analysis and render the effective numbering and fragment boundaries.

#### Scenario: Numbered loop and standalone deactivation

- **WHEN** a sequence uses `autonumber 1`, an extended dash message, a nested loop and standalone `B--`
- **THEN** message numbering advances in source order without changing authored text, the loop encloses its own contents, and B's lifetime ends at the standalone command

#### Scenario: Numbering format, stop and resume

- **WHEN** a sequence sets a supported explicit number format and step, stops numbering and then resumes it
- **THEN** rendered messages follow the oracle for formatted numbers, unnumbered messages and the resumed counter

### Requirement: Sequence dividers and participant grouping variants

The frontend SHALL accept the pinned sequence divider tokens, supported nested participant boxes and compact box closing syntax. It SHALL retain divider origins and authored ordering, group membership and participant identity.

#### Scenario: Divider between interactions

- **WHEN** messages in one sequence are separated by a double or triple equals divider
- **THEN** the divider appears between the messages with its authored text, and it does not introduce a message or alter participant lifetimes

#### Scenario: Nested boxes and repeated participant

- **WHEN** Teoz input nests a box inside another box and an accepted repeated declaration names the same participant
- **THEN** the verified group bounds and participant display order follow the pinned behavior and messages keep the resolved participant identity

### Requirement: Residual Sequence statement and label boundaries

The PlantUML frontend SHALL preserve the verified statement boundaries and multiline labels in Sequence input. It SHALL retain authored text, origins and event order.

#### Scenario: An accepted form spans physical lines

- **WHEN** a Sequence source contains a verified multiline statement or label beside ordinary messages
- **THEN** analysis associates the text with its intended event or annotation, and rendering retains its visible content and order

#### Scenario: A malformed form is followed by a valid sibling block

- **WHEN** the verified grammar rejects a malformed Sequence form
- **THEN** the diagnostic identifies the authored range and the valid sibling remains inspectable and renderable
