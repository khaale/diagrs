# notations/plantuml/shared-language Specification

## Purpose
Preserve the shared features of unchanged PlantUML UML documents.

## Requirements

### Requirement: Shared input and presentation semantics

The frontend SHALL expose block boundaries, comments and origins, include resolution, skin parameters, styles and themes, annotations and notes, sprites, visibility and grouping, orientation, pragmas and common text and link constructs for the supported UML inputs.

#### Scenario: Shared commands across families

- **WHEN** unchanged component and sequence fixtures use the same theme with a local override, a stereotype style, document annotation and a link
- **THEN** the frontend preserves the source and associations, resolves the expected effective property for each applicable element and performs no fetch for a plain link.

#### Scenario: Mixed blocks and visibility

- **WHEN** a multi-block fixture contains a grouped or hidden element and a malformed sibling block
- **THEN** the valid model retains its entities and view directives and the sibling has independent located diagnostics.

### Requirement: Resource and evaluation boundaries

The frontend SHALL support explicitly authorized file, standard-library and URL resources under the same policy for includes, themes and nested expansion. It SHALL preserve call-site provenance and diagnose operations beyond the supported preprocessor subset.

#### Scenario: Approved external resource

- **WHEN** a fixture uses a URL with relative children from a permitted application resolver
- **THEN** the resulting model has the reviewed declarations and a traceable include chain. With URL access disabled the same request produces a denial and zero fetches.

#### Scenario: Bounded library evaluation

- **WHEN** an approved theme or library invokes supported preprocessing and another fixture requires an unimplemented TIM operation
- **THEN** the first matches the reviewed facts and the second yields a located coverage diagnostic and a partial result.
