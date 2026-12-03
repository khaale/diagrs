# notations/plantuml/url-resources Specification

## Purpose
TBD - created by archiving change complete-plantuml-url-resources. Update Purpose after archive.

## Requirements

### Requirement: Opt-in URL resources

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Nested remote include and theme

- **WHEN** a granted caller renders a document using a URL include, relative child and URL theme from a controlled test origin
- **THEN** the allowed resources are available, canonical origins resolve correctly and each supported host reproduces the reviewed model and appearance.

#### Scenario: Denied and unsuccessful resolution

- **WHEN** a request lacks the grant, a redirect leaves allowed destinations, or a response exceeds budget
- **THEN** denied destinations receive zero requests; denied, unavailable and over-budget outcomes remain distinguishable and located.
