# notations/plantuml/compatibility-fixtures Specification

## Purpose
Define reproducible compatibility cases for checking dialect acceptance and expected semantic facts.

## Requirements

### Requirement: Portable source cases

Each case SHALL identify its provenance and pinned Java version and preserve the original source and relative include structure.

#### Scenario: Clean checkout

- **WHEN** a contributor runs the documented oracle against a case containing a local include
- **THEN** the include resolves and the observed acceptance or rejection matches the recorded expectation without using the local research checkouts.

### Requirement: Independent expectations

Each case SHALL provide schema-valid JSON expectations per diagram block and identify the semantic assertions under test.

#### Scenario: Successful parse with missing information

- **WHEN** a candidate accepts the hidden-edge fixture but drops the directional constraint
- **THEN** the acceptance comparison passes and the semantic comparison reports the missing constraint.
