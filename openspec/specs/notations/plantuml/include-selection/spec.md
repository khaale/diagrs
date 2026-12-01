# notations/plantuml/include-selection Specification

## Purpose
Select source blocks and subparts from granted local PlantUML resources.

## Requirements

### Requirement: Local include selectors and subparts

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Select a block or subpart

- **WHEN** a main file selects one of several named or indexed blocks or a named subpart containing a nested include
- **THEN** only selected commands contribute model facts; each origin points into its original file and subpart selection and ordering agree with pinned Java. Native diagrs input follows the documented zero-based and named block selector syntax.

#### Scenario: Apply pinned local block behavior through the PlantUML shim

- **WHEN** a caller uses the `plantuml` shim with a granted ordinary local include containing a block suffix
- **THEN** the first block expands in file and stdin modes even if the numeric or named selector is absent from the source, as in Java PlantUML 1.2026.2. The suffix does not alter resource permissions, resolver identity, or named subpart selection.

#### Scenario: Repeated and failed selections

- **WHEN** different selectors address the same resource, or a requested part is missing, recursive or denied
- **THEN** include-once and repetition match the pinned verdict where applicable, a failure is located, and a denied request performs zero lookups.
