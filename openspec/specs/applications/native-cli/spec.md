# applications/native-cli Specification

## Purpose
Expose native diagram inspection, validation, rendering and compatibility modes.

## Requirements

### Requirement: Native diagram inspection and rendering

The native command SHALL expose configured capabilities, strict checking, machine-readable inspection of concrete syntax and family semantics, and rendering through the public facade. Analysis results SHALL use the portable schema and carry authored source locations.

#### Scenario: Catalog inspection from stdin

- **WHEN** a caller analyzes a mixed document through stdin
- **THEN** inspect returns ordered blocks and the selected AST or semantic facts, including identities, relationships and located diagnostics for recoverable blocks. Strict checking signals failure for an incomplete block.

#### Scenario: Select a block and engine

- **WHEN** a caller selects a block, a compatible engine and SVG or PNG output
- **THEN** the CLI writes the selected artifact to the requested destination. An ambiguous selection produces a documented failure.

### Requirement: Unified native distribution

The native CLI SHALL install as `diagrs` and provide the `plantuml` and `mmdc` compatibility modes in that executable. An archive for a declared target SHALL contain that executable and sibling launchers that forward arguments and exit status to the corresponding modes.

#### Scenario: Clean installation

- **WHEN** a consumer unpacks the archive for a supported target into an empty prefix
- **THEN** the installed command can report its capabilities and render a bundled-font fixture, and both launchers resolve the sibling executable and report their versions.
