# core/model/sequence Specification

## Purpose
Expose ordered interactions, participant identities and branching structure independently of notation and rendering.

## Requirements

### Requirement: Branch and participant queries

The sequence model SHALL expose participant identities, message endpoints and labels, source origins and ordered events within each branch.

#### Scenario: Alternative paths

- **WHEN** two branches contain exchanges with the same participant
- **THEN** a query for one branch returns only its messages in source order, and all references point to the same participant identity.

### Requirement: Lifetimes and parallel events

The model SHALL preserve activation intervals, external endpoints and explicit parallel relationships.

#### Scenario: Incoming call

- **WHEN** a message enters the interaction from an external endpoint
- **THEN** the message retains that endpoint and participant enumeration lists only participants in the interaction.
