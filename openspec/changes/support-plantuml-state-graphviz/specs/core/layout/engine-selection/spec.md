## ADDED Requirements

### Requirement: Offer verified conventional layout for PlantUML State

PlantUML State SHALL offer a qualified conventional Graphviz backend on hosts that ship it and retain explicit ELK selection.

#### Scenario: Conventional placement for a State diagram

- **WHEN** the caller requests a qualified Graphviz backend for a State diagram with nested states and labeled transitions
- **THEN** the chosen backend produces placed geometry with the original occurrence IDs, authored attachment and containment

#### Scenario: Explicit ELK

- **WHEN** the same source explicitly selects ELK
- **THEN** the pipeline renders it with the registered ELK backend

#### Scenario: Conventional default when bundled

- **WHEN** the built-in PlantUML State pipeline has the qualified portable Graphviz engine and no override, source request or application default selects another engine
- **THEN** the pipeline selects the portable Graphviz engine and propagates any layout error from that engine
