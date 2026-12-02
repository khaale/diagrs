## ADDED Requirements

### Requirement: Inspect and render basic YAML diagrams

The frontend SHALL recognize `@startyaml` and `@endyaml` and expose ordered mappings, sequences and scalar values through the data model, inspection and rendering. Malformed input SHALL produce a located diagnostic and preserve valid sibling blocks.

#### Scenario: YAML in a mixed pipe

- **WHEN** a batch contains a valid UML block, a YAML block with ordered keys and nested values, and a valid JSON block
- **THEN** inspection exposes the YAML data in authored order and supported pipe rendering emits all three SVGs in source order

#### Scenario: Malformed YAML with a valid sibling

- **WHEN** a malformed YAML block is followed by a valid UML block
- **THEN** the YAML block produces a located diagnostic and the UML block remains inspectable and renderable

#### Scenario: Nested data presentation

- **WHEN** a YAML mapping contains scalar values and nested collections
- **THEN** SVG and PNG display ordered table rows and connect each collection-valued row to its nested table using the shared structured data presentation
