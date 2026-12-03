# notations/plantuml/yaml-input Specification

## Purpose
TBD - created by archiving change support-plantuml-yaml-input. Update Purpose after archive.

## Requirements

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

### Requirement: Accept verified PlantUML YAML extensions

PlantUML YAML SHALL accept a standalone bare percent scalar, bracket-prefixed text in block mapping keys and sequence items, and the legacy YAML closing marker while preserving authored source ranges and standard YAML parsing.

The bracket extension covers plain bracket labels without quote characters or nested collection delimiters. The text suffix begins with a character other than a flow separator, closing delimiter or mapping colon.

#### Scenario: Bare percent and bracket-prefixed block text

- **WHEN** a YAML diagram contains a standalone bare `%` as a value and bracket-prefixed block text such as the key `[west] region` and the list item `- [v3] queued`
- **THEN** inspection and rendering expose the literal percent string and complete key and list item text in authored order, with inspection ranges on the original UTF-8 bytes

#### Scenario: Legacy YAML close

- **WHEN** a YAML diagram ends with a physical `@enduml` line followed by an optional redundant `@endyaml` and a valid UML sibling, with optional blank lines or line comments before the redundant marker
- **THEN** both diagrams remain independently renderable in source order without a spurious trailing-marker error

#### Scenario: Standard YAML and literal bodies

- **WHEN** a YAML diagram contains standard flow collections or quoted or block scalar content that resembles the compatibility syntax
- **THEN** those values retain their standard interpretation and source ranges
