# notations/plantuml/visibility-and-groups Specification

## Purpose
TBD - created by archiving change complete-plantuml-visibility-and-groups. Update Purpose after archive.

## Requirements

### Requirement: Stereotype visibility and structural grouping

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Selective visibility

- **WHEN** hide/show targets aliases, kinds or stereotypes with overlapping selections in supported families
- **THEN** the visible occurrences and stereotype labels match pinned Java and inspection retains their identities.

#### Scenario: Groups and direction

- **WHEN** nested containers, together groups or conflicting direction hints occur in one diagram
- **THEN** the pinned family-specific behavior or rejection is reproduced; visible groups preserve containment and endpoint identity.

### Requirement: Class method portion visibility

The frontend SHALL apply verified Class method-portion selectors to presentation. Classifier and method identities and authored facts SHALL remain available for inspection.

#### Scenario: An ordered Class visibility rule restores selected methods

- **WHEN** a Class block hides methods globally and shows them for one verified target
- **THEN** rendering shows the target's methods and hides the other methods
- **AND** inspection retains all method declarations and their origins
