# core/analysis/portable-inspection Specification

## Purpose
Exchange source-linked syntax and semantic analysis across hosts through versioned schemas.

## Requirements

### Requirement: Portable inspection result

The facade SHALL provide a versioned, schema-described representation for exchanging inspection results. It SHALL preserve block order and identity, notation, family when resolved, completeness, diagnostics and authored source references. A syntax projection SHALL retain notation-specific nodes. A model projection SHALL retain the family-specific facts exposed for inspection.

#### Scenario: Consumers compare semantic facts

- **WHEN** two hosts inspect the same mixed component and sequence fixture with equivalent resource identities and options
- **THEN** their model projections agree on aliases, containment, relation endpoints, participant identities, branch-local message order and authored ranges. Source references identify their file and use half-open UTF-8 byte offsets.

#### Scenario: Recoverable input

- **WHEN** a block contains a recoverable error
- **THEN** its projection includes the available facts and located diagnostics and preserves the completeness and identity of its siblings.
