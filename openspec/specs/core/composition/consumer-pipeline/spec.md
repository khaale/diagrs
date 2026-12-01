# core/composition/consumer-pipeline Specification

## Purpose
Allow a downstream Rust application to take a caller-defined diagram family from source to a queryable model and an exported scene through public interfaces.

## Requirements

### Requirement: Analysis through a consumer-defined pipeline

The public API SHALL let a separate consumer crate register its own frontend and typed family, query a block's entities and directed relations, and resolve their identities to authored source with presentation disabled.

#### Scenario: Check an inventory in an analysis-only build

- **WHEN** a consumer analyzes two declarations and one directed relation in its own notation and checks the entities against a catalog containing only the first
- **THEN** it enumerates both entities once, resolves the relation's ordered endpoints to those identities, and locates the missing entity's name in the original file using its exact UTF-8 byte range
- **AND** the consumer builds and runs this query with graphics, layout and output dependencies absent from its resolved build graph.

### Requirement: Render through caller-supplied stages

The facade SHALL let the consumer compose a presenter, compatible engine and exporter for its registered family. A per-call engine selection SHALL affect the exported placement for that call while preserving occurrence-to-source navigation and the application default.

#### Scenario: Observe a replacement engine in the exported artifact

- **WHEN** the consumer renders the same analyzed block with its default engine, then with a one-call replacement that places elements differently, then with the default selection again
- **THEN** the in-memory exporter's artifact has its declared media type and contains the corresponding scene edge coordinates for each run. The replacement changes those coordinates and the third run reproduces the first placement
- **AND** the consumer can follow the painted edge's occurrence through the view and model to the original relation command for both placements.

#### Scenario: Request rendering without an installed engine

- **WHEN** the consumer analyzes the same source with its frontend, family and presenter registered and requests rendering with no layout engine available for that family
- **THEN** rendering returns a diagnostic identifying the family and source block, and the original analysis result still exposes both entities, the relation and their source ranges.
