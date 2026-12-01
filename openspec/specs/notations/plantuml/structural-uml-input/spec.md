# notations/plantuml/structural-uml-input Specification

## Purpose
Expose Class, Object, Use Case and Deployment diagrams for programmatic analysis.

## Requirements

### Requirement: Class input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Class diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Class fixture

- **WHEN** an analysis-only consumer opens unchanged input containing classes and interfaces with members, inheritance and a labeled association
- **THEN** a consumer queries member ownership, relation kinds, endpoints and authored locations.

### Requirement: Object input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Object diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Object fixture

- **WHEN** an analysis-only consumer opens unchanged input containing objects with field values and a labeled link
- **THEN** a consumer queries instance identities, values and the link without interpreting instances as classes.

### Requirement: Use Case input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Use Case diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Use Case fixture

- **WHEN** an analysis-only consumer opens unchanged input containing actors, use cases, a system boundary and include or extend relationships
- **THEN** a consumer queries actor and use-case kinds, containment, directed relation labels and endpoints.

### Requirement: Deployment input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Deployment diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Deployment fixture

- **WHEN** an analysis-only consumer opens unchanged input containing nested nodes and artifacts linked across deployment boundaries
- **THEN** a consumer resolves deployed artifacts, containment and the typed relation to the original declaration and connection.

### Requirement: Typed descriptions in a component context

The PlantUML frontend SHALL preserve the explicit element kinds, declaration origins,
aliases, names, containment and resolved relationships of the pinned description
declaration inventory in blocks identified as Component. The structural presenter
SHALL pass the visible shape and its authored style through to SVG and PNG exports.

#### Scenario: Explicit data services in a component diagram

- **WHEN** a component diagram declares databases and a queue and connects components or notes to them
- **THEN** analysis resolves those references to the original typed declarations and their source ranges
- **AND** the renderer draws database cylinders and horizontal queues, attaching edges and notes to the corresponding silhouettes.

#### Scenario: Overlapping declaration keywords

- **WHEN** a Sequence block declares a database or queue participant, or a Deployment block declares nodes and artifacts
- **THEN** analysis retains the respective Sequence or Deployment family.

#### Scenario: Focused component glyph and socket compatibility

- **WHEN** a component fixture uses external-label glyphs, an aliased package, collections, stacks, or a socket link
- **THEN** the presenter places external labels centered below their glyphs in either flow direction and paints the package tab, sheet silhouettes and socket arcs
- **AND** analysis connects each socket link's original resolved endpoints and retains its authored location.

#### Scenario: Shape contours in a compound diagram

- **WHEN** a component diagram contains elongated cloud containers or a Person glyph
- **THEN** cloud lobes remain bounded by the placed container, and the Person head and body share a continuous contour.
