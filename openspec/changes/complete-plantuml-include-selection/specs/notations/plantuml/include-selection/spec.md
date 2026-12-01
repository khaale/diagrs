## ADDED Requirements

### Requirement: Local include selectors and subparts

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Select a block or subpart

- **WHEN** a main file selects one of several named or indexed blocks or a named subpart containing a nested include
- **THEN** only selected commands contribute model facts; each origin points into its original file and subpart selection and ordering agree with pinned Java. Local file block selectors follow the documented zero-based and named syntax because pinned Java 1.2026.2 ignores their suffixes.

#### Scenario: Repeated and failed selections

- **WHEN** different selectors address the same resource, or a requested part is missing, recursive or denied
- **THEN** include-once and repetition match the pinned verdict where applicable, a failure is located, and a denied request performs zero lookups.
