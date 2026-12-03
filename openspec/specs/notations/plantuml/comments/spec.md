# notations/plantuml/comments Specification

## Purpose
TBD - created by archiving change complete-plantuml-comments. Update Purpose after archive.

## Requirements

### Requirement: Inline and multiline comments

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Split command

- **WHEN** an inline block comment separates parts of a declaration or relation, including non-ASCII text
- **THEN** the verdict and surviving facts match Java, comment spans select the original bytes and diagnostic offsets after the gap remain correct.

#### Scenario: Lexical boundaries

- **WHEN** quoted delimiters, multiline comments and a following sibling block occur in the same fixture
- **THEN** literal text, command boundaries and the valid sibling survive according to the pinned oracle.
