# core/semantics/process Specification

## Purpose
Represent process identities, nodes and control flow for typed inspection.

## Requirements

### Requirement: Inspect process identity and control flow

A registered process family SHALL expose process and element identities, kinds, names, containment, flow endpoints and source origins through typed queries and portable v2 inspection.

#### Scenario: Branching process

- **WHEN** a process contains a start event, task, exclusive gateway, two outgoing branches and end events
- **THEN** a graphics-free consumer can enumerate these elements, distinguish their kinds, resolve each sequence flow to source and target IDs, and navigate to the authored element and flow declarations.
