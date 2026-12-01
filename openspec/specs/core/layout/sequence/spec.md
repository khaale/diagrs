# core/layout/sequence Specification

## Purpose
Place sequence events, lifelines and enclosing fragments through the public family layout contract.

## Requirements

### Requirement: Event geometry

The library SHALL provide a replaceable sequence engine that places parallel messages on a shared row and represents branch boundaries and activation intervals in the placed view.

#### Scenario: Engine replacement

- **WHEN** a caller replaces the built-in engine for a view containing parallel events and activations
- **THEN** both engines receive the same semantic relationships, and the shared exporter accepts both sets of placed geometry.

#### Scenario: A call override preserves source-defined parallelism

- **WHEN** the same sequence view with an explicit parallel group is placed once with the built-in engine and once with a caller override
- **THEN** both requests carry the same parallel group and event identities, the built-in engine aligns its messages, and selecting a different engine leaves the group's meaning intact.

#### Scenario: Built-in placement

- **WHEN** the built-in engine lays out two parallel messages inside an alternative fragment with an active participant
- **THEN** the message rows align, the fragment encloses the appropriate events, and the activation bar spans the specified interval.
