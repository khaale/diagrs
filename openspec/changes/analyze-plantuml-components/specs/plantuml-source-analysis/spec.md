## Purpose

Expose typed PlantUML syntax and navigable source origins to analysis clients.

## ADDED Requirements

### Requirement: Expanded syntax and source provenance

The library SHALL expose typed commands and byte ranges and map expanded constructs to their available invocation and definition origins.

#### Scenario: Procedure in an include

- **WHEN** a local included procedure declares a component at a call site
- **THEN** the AST consumer can navigate from the generated declaration to the invocation and the definition in the included file.

### Requirement: Recovery diagnostics

The frontend SHALL retain the source of an unsupported command and mark the resulting analysis as incomplete.

#### Scenario: Unknown command between recognized declarations

- **WHEN** an input contains a command the frontend cannot interpret
- **THEN** the caller can inspect its location, diagnostic and the successfully analyzed declarations.
