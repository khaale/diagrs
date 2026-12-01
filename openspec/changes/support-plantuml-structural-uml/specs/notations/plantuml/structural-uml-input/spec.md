## Purpose

Expose Class, Object, Use Case and Deployment diagrams for programmatic analysis.

## ADDED Requirements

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
