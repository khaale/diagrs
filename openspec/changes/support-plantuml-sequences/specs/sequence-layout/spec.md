## Purpose

Place sequence events, lifelines and enclosing fragments through the public family layout contract.

## ADDED Requirements

### Requirement: Event geometry

The library SHALL provide a replaceable sequence engine that places parallel messages on a shared row and represents branch boundaries and activation intervals in the placed view.

#### Scenario: Engine replacement

- **WHEN** a caller replaces the built-in engine for a view containing parallel events and activations
- **THEN** both engines receive the same semantic relationships, and the shared exporter accepts both sets of placed geometry.

#### Scenario: Built-in placement

- **WHEN** the built-in engine lays out two parallel messages inside an alternative fragment with an active participant
- **THEN** the message rows align, the fragment encloses the appropriate events, and the activation bar spans the specified interval.
