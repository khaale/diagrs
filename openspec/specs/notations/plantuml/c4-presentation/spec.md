# notations/plantuml/c4-presentation Specification

## Purpose
Render supported C4 library output with its visible roles, assets and relationship styles.

## Requirements

### Requirement: Render the exercised C4 library presentation

The default structural presentation SHALL carry the selected library's visible element distinctions, text and relationship into SVG and PNG while preserving semantic facts.

#### Scenario: Open the unchanged C4 container example

- **WHEN** a caller renders the example with the required permissions and opens the generated image
- **THEN** the user sees the person pictogram, distinct person and container colors, the two stereotype labels, User, API, [Rust], and a labeled arrow from User to API. Text and glyphs fit their cards.

#### Scenario: Same-name local procedure

- **WHEN** a local procedure named Person expands to an ordinary user-defined rectangle
- **THEN** the rectangle uses the authored presentation. The macro name alone supplies no visual treatment.
