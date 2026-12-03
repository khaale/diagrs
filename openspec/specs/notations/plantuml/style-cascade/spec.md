# notations/plantuml/style-cascade Specification

## Purpose
TBD - created by archiving change complete-plantuml-style-cascade. Update Purpose after archive.

## Requirements

### Requirement: Style selectors and skin parameters

The implementation SHALL provide the behavior for the source forms, properties and hosts verified in the PlantUML 1.2026.2 compatibility inventory and preserve authored source locations.

#### Scenario: Package shape

- **WHEN** project-puml-architecture specifies packageStyle frame
- **THEN** the directive is recognized and the visible package frame matches pinned Java in kind and containment.

#### Scenario: Cascade and consumers

- **WHEN** root, family, stereotype, inline and skinparam rules compete for individual properties
- **THEN** effective values and their visible effects match pinned cases, including font measurement, decoration and geometry wherever applicable.

### Requirement: Connector stroke compatibility by family

The implementation SHALL support the connector stroke styles accepted by the pinned PlantUML release for implemented families. It SHALL preserve the effective pattern, width, color and visibility in SVG and PNG while retaining the authored origins and connection semantics.

#### Scenario: Explicit connector styles

- **WHEN** a diagram uses oracle-accepted plain, dashed, dotted and bold connector styles, including a supported combination of pattern, color and thickness
- **THEN** the exports reflect their effective strokes with the authored directions and endpoint decorations

#### Scenario: Hidden ordering link

- **WHEN** a diagram uses an oracle-accepted hidden relation that constrains layout
- **THEN** the relation still constrains placement and produces no visible shaft or head
