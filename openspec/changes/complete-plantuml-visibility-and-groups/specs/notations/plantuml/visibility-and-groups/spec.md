## ADDED Requirements

### Requirement: Stereotype visibility and structural grouping

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Selective visibility

- **WHEN** hide/show targets aliases, kinds or stereotypes with overlapping selections in supported families
- **THEN** the visible occurrences and stereotype labels match pinned Java and inspection retains their identities.

#### Scenario: Groups and direction

- **WHEN** nested containers, together groups or conflicting direction hints occur in one diagram
- **THEN** the pinned family-specific behavior or rejection is reproduced; visible groups preserve containment and endpoint identity.
