# notations/plantuml/sequence-input Specification

## Purpose
Expose PlantUML sequence commands and lower their source-specific semantics into the shared interaction model.

## Requirements

### Requirement: Sequence input through the public frontend

The PlantUML frontend SHALL recognize a supported sequence block from its expanded commands, expose typed nodes for participants, messages, activation changes and alternative branches, and preserve the source origins of those commands. A message between two named, undeclared participants SHALL introduce participant identities that later messages can reuse.

#### Scenario: Source-only sequence

- **WHEN** a caller submits a complete PlantUML block containing only `Client -> Billing : pay`
- **THEN** the frontend identifies a sequence diagram, exposes the original arrow token and source range, and returns two participants and one labeled message through the sequence model.

#### Scenario: Teoz parallel marker

- **WHEN** a sequence block uses `!pragma teoz true` and prefixes a supported second message with `&`
- **THEN** the AST retains the directive, marker and their spans, and the model identifies the two parallel events before any engine is selected.

#### Scenario: Mixed-family source via the analysis facade

- **WHEN** a caller analyzes a file with one component block and one sequence block using both analysis families with presentation disabled
- **THEN** each result identifies its own family, block, typed model, completeness and diagnostics. Reusing an alias in both blocks preserves the two distinct identities.
