# core/layout/engine-selection Specification

## Purpose
Allow applications to configure, select and supply family-specific layout implementations through the library.

## Requirements

### Requirement: Selection and isolation

The layout API SHALL accept a caller-supplied implementation and choose among compatible engines in descending order of call override, source request, application family default and library default. Call settings SHALL be isolated.

#### Scenario: One-call override

- **WHEN** two calls lay out the same view and only the first overrides the engine and spacing
- **THEN** the first uses the supplied settings, the second uses its normal selection, and both results use the same view identities.

### Requirement: Capabilities and diagnostics

Engines SHALL declare capabilities and report unsupported settings, unavailable selections and unsatisfied required constraints. Any substitution SHALL be identified to the caller.

#### Scenario: Incompatible request

- **WHEN** a diagram requests an engine unavailable for its family
- **THEN** a diagnostic identifies the request and family and identifies any fallback that was used.

#### Scenario: Independent concurrent calls

- **WHEN** callers lay out the same view concurrently with distinct supported spacing values
- **THEN** each result reflects its call's setting and the application default is preserved.

### Requirement: Interoperable measured input and placed output

Built-in and caller-supplied engines SHALL receive measured label bounds, view occurrence IDs and the applicable family constraints. Placed output SHALL use logical pixels in the root view's coordinate system, with the origin at the top left, x increasing rightwards and y downwards. Rectangles use a top-left position and extent. All port anchors, route points and label positions SHALL use the same frame at every nesting depth. Output scaling belongs to the exporter.

#### Scenario: An exporter consumes third-party geometry

- **WHEN** a caller supplies an engine that places a child port at root position (140, 80) inside a container whose origin is (100, 50)
- **THEN** at unit scale the scene places the route endpoint at (140, 80), and the exported geometry incorporates the parent offset exactly once.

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
