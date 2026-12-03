# notations/plantuml/library-preprocessing Specification

## Purpose
TBD - created by archiving change complete-plantuml-library-preprocessing. Update Purpose after archive.

## Requirements

### Requirement: Bounded library preprocessing

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Library call compatibility

- **WHEN** a supported library invokes nested procedures with defaults, named arguments or legacy definitions exercised by the inventory
- **THEN** expansion reproduces the oracle facts and retains both authored call and definition origins.

#### Scenario: Bounded control flow

- **WHEN** a supported theme or library uses conditions, loops, functions and expressions, then a control disables one grant or exhausts a budget
- **THEN** the permitted run has the reviewed effect and each control produces the specific located denial or limit without executing the denied operation.
