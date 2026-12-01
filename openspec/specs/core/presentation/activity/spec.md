# core/presentation/activity Specification

## Purpose
Render supported Activity control flow and preserve its source associations.

## Requirements

### Requirement: Render Activity control flow

The registered Activity presentation pipeline SHALL render supported actions, initial and final nodes, decisions, merges and directed flows from the typed model, including branch labels and source mappings.

#### Scenario: Styled decision and merge

- **WHEN** a caller renders the unchanged activity-style fixture
- **THEN** SVG and PNG show the start, Receive request, ready? decision, labeled yes/no paths, Ship order, Queue retry, merge and stop. The exercised action fill, text and border colors, diamond fill and arrow color are visible where applicable.

#### Scenario: Mixed file

- **WHEN** a caller renders mixed-sequence-activity
- **THEN** both blocks have independently selectable images, and the Activity block shows Process request between its initial and final nodes.

#### Scenario: Equivalent supported syntax

- **WHEN** modern and legacy inputs yield the same supported Activity facts
- **THEN** they use the same presentation pipeline and scene elements resolve to the respective authored sources.

#### Scenario: Incomplete input

- **WHEN** a block contains an unsupported construct
- **THEN** the caller retains its analysis diagnostics and any surviving preview is labeled partial.
