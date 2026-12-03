# notations/plantuml/source-analysis Specification

## Purpose
Expose typed PlantUML syntax and navigable source origins to analysis clients.

## Requirements

### Requirement: Expanded syntax and source provenance

The library SHALL provide independent access to the authored document, expanded text with its origin map, and typed AST for a selected block. Each span SHALL identify its file or expansion and a half-open UTF-8 byte range. For a supported local procedure call the map SHALL retain the invocation, definition and include chain for each command it produces.

#### Scenario: Procedure in an include

- **WHEN** a procedure in a locally included file emits two commands from one invocation following a multibyte character
- **THEN** a caller can read the original directive and invocation, inspect both commands in the expanded text, slice each command at its AST span, and locate the invocation and definition for each through the origin map before building a semantic model.

#### Scenario: Application-provided includes

- **WHEN** an application supplies the main document and a relative include through its own resolver
- **THEN** preprocessing uses the supplied contents and the origin map identifies the corresponding files and source spans.

### Requirement: Recovery diagnostics

Recovery SHALL retain the source and diagnostic for an unhandled command and expose successfully analyzed elements as a partial inventory. Strict validation SHALL succeed only for a complete block free of errors. A located syntax error and an incomplete analysis SHALL both prevent strict success. The frontend SHALL distinguish a diagnosed syntax error from an unrecognized construct whose validity it cannot determine.

#### Scenario: Unknown command between recognized declarations

- **WHEN** an input contains a command the frontend cannot interpret
- **THEN** the caller can inspect its location, diagnostic and the successfully analyzed declarations.

#### Scenario: Strict check after recovery

- **WHEN** the same block has usable declarations and an unrecognized command
- **THEN** the editor can obtain the partial inventory, strict validation fails with the diagnostic, and a catalog consumer can distinguish that inventory from a complete one.

#### Scenario: Invalid and unsupported fixtures

- **WHEN** the conformance suite exercises a known syntax error in a supported production and a Java-accepted construct outside the frontend's coverage
- **THEN** strict validation fails for both. The known syntax error has a located syntax-error diagnostic, the unsupported construct has a coverage diagnostic, and the suite records their different Java outcomes independently.

### Requirement: Compatible PlantUML block closing and Jaws notes

The frontend SHALL accept the pinned and verified closing forms for UML blocks and the verified multiline Jaws note forms. It SHALL retain authored source ranges and prevent literal note text from executing as a directive.

#### Scenario: An alternate closer precedes a valid sibling

- **WHEN** a UML block uses a verified alternate close and is followed by a valid sibling
- **THEN** the frontend identifies both blocks and keeps them separately inspectable and renderable

#### Scenario: A Sequence note contains a Jaws multiline block

- **WHEN** an accepted Sequence note uses the verified `!!!` form
- **THEN** inspection and rendering preserve both text lines and their authored origins

#### Scenario: Malformed framing or a literal data marker

- **WHEN** a closing marker or multiline form is malformed or appears inside an authored literal
- **THEN** the frontend preserves literal data and reports applicable diagnostics locally while retaining valid sibling blocks
