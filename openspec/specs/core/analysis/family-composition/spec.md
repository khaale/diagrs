# core/analysis/family-composition Specification

## Purpose
Let a Rust application combine independently supplied input notations and semantic families and query their models before presentation.

## Requirements

### Requirement: Typed analysis and open family registration

An application SHALL be able to use a frontend's concrete AST directly and to register a linked frontend and its typed family pipeline with the facade. Each block result SHALL identify the block, family when recognized, completeness, diagnostics, and any recovered model and source-linked presentation data. A consumer SHALL be able to introduce a family through public contracts and query it with presentation disabled.

#### Scenario: An external frontend introduces its own semantics

- **WHEN** a consumer crate registers its own small test notation and family alongside PlantUML and asks for that family's typed model
- **THEN** the facade dispatches by the registered family key and the consumer can query the model and trace an element to its source. The build requires neither a change to the library's built-in family list nor a graphics, layout or export dependency.

#### Scenario: Missing family support

- **WHEN** a selected frontend identifies a block's family and the application has no matching analysis pipeline
- **THEN** the result identifies the block and family, reports a located diagnostic and leaves other supported blocks independently queryable.
