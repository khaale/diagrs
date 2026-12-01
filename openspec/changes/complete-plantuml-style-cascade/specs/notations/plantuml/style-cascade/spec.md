## ADDED Requirements

### Requirement: Style selectors and skin parameters

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Package shape

- **WHEN** project-puml-architecture specifies packageStyle frame
- **THEN** the directive is recognized and the visible package frame matches pinned Java in kind and containment.

#### Scenario: Cascade and consumers

- **WHEN** root, family, stereotype, inline and skinparam rules compete for individual properties
- **THEN** effective values and their visible effects match pinned cases, including font measurement, decoration and geometry wherever applicable.
