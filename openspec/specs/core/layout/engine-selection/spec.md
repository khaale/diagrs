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
