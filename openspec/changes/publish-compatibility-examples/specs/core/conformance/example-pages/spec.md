## ADDED Requirements

### Requirement: Executable compatibility examples

Each published example SHALL use a structured case description shared by the end-to-end check and Markdown generator. The check SHALL run the declared input and options against the public API and verify the selected observations against reviewed expectations.

#### Scenario: Changed behavior

- **WHEN** a scoped observation disagrees with the case expectation
- **THEN** generation and verification fail with the case identity and the mismatched observation.

### Requirement: Linked case pages

Each documented verified matrix case SHALL link to a Markdown page showing its description, unchanged input, and verified output. One page MAY cover multiple rows that exercise the same fixture. The generator SHALL distinguish diagnostics, partial models, rendered examples and upstream comparison results where applicable.

#### Scenario: Recovery example

- **WHEN** a case asserts a located diagnostic and a partial model
- **THEN** the linked page shows the original input, diagnostic and surviving observations and identifies the partial result.

#### Scenario: Regeneration

- **WHEN** a published page or requested export is stale or missing
- **THEN** the documented check command fails and names the affected case or path.
