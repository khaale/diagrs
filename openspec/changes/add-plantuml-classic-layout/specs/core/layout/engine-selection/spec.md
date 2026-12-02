## ADDED Requirements

### Requirement: PlantUML structural layout selection

Hosts that ship Rust Graphviz SHALL use it by default for Component, Class, Object, Use Case and Deployment blocks authored in PlantUML. Engine selection SHALL honor existing explicit overrides and application configuration. A layout failure SHALL report the selected engine's diagnostics without an implicit substitution. An export failure SHALL report the exporter error without changing the engine.

#### Scenario: Authored ELK request

- **WHEN** a compatible host renders two structural blocks with no caller override, one without an engine request and one with `!pragma layout elk`
- **THEN** the ordinary block uses the documented host default and the explicitly annotated block uses ELK when available

#### Scenario: A nested graph has no engine request

- **WHEN** an ordinary PlantUML structural block contains nested groups on a host that ships Rust Graphviz
- **THEN** the host uses Rust Graphviz with the same default as for a flat graph

#### Scenario: The default engine fails

- **WHEN** Rust Graphviz fails to place a PlantUML block that did not request another engine
- **THEN** the failure identifies Rust Graphviz and the host does not attempt ELK

#### Scenario: The selected layout exceeds the PNG raster limit

- **WHEN** Rust Graphviz places a supported PlantUML block and its scene exceeds the PNG raster limit at the requested scale
- **THEN** SVG remains available and PNG returns the raster-limit diagnostic

#### Scenario: The portable backend is absent

- **WHEN** a built-in structural pipeline runs without Rust Graphviz
- **THEN** the library default remains ELK and an explicit Rust Graphviz request reports that the engine is unavailable
