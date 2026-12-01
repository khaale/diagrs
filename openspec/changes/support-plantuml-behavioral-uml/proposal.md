## Why

Architecture tools need to inspect unchanged PlantUML Activity, State and Timing diagrams.

## What Changes

- Expose public AST and typed queries for typed control flow, state transitions and time-based events.
- Add independently reviewed compatibility cases for every named type.

## Capabilities

### New Capabilities

- `notations/plantuml/behavioral-uml-input` — Analyze Activity, State and Timing source and navigate the resulting facts to their authored locations.

## Impact

Uses the public family composition and source contracts, the M5 conformance harness and shared-language support as it lands. Can proceed independently of the additional structural types.
