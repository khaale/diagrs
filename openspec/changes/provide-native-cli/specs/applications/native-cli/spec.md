## ADDED Requirements

### Requirement: Native diagram inspection and rendering

The native command SHALL expose configured capabilities, strict checking, machine-readable inspection of concrete syntax and family semantics, and rendering through the public facade. Analysis results SHALL use the portable schema and carry authored source locations.

#### Scenario: Catalog inspection from stdin

- **WHEN** a caller analyzes a mixed document through stdin
- **THEN** inspect returns ordered blocks and the selected AST or semantic facts, including identities, relationships and located diagnostics for recoverable blocks. Strict checking signals failure for an incomplete block.

#### Scenario: Select a block and engine

- **WHEN** a caller selects a block, a compatible engine and SVG or PNG output
- **THEN** the CLI writes the selected artifact to the requested destination. An ambiguous selection produces a documented failure.

### Requirement: Independent distribution

The native CLI SHALL install as `diagrs` independently of compatibility executables. Its packaged build SHALL support the documented commands on each declared target.

#### Scenario: Clean installation

- **WHEN** a consumer unpacks the archive for a supported target into an empty prefix
- **THEN** the installed command can report its capabilities and render a bundled-font fixture.
