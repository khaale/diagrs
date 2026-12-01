## Why

Sequence diagrams exercise event ordering, branches and lifetimes. They need a queryable family model and placement rules shared across frontends.

## What Changes

- Recognize PlantUML sequence source, expose its typed AST and lower its commands into the shared family model.
- Provide a replaceable sequence layout implementation.

## Capabilities

### New Capabilities

- `notations/plantuml/sequence-input` — Recognize sequence blocks and preserve PlantUML event syntax and origins.

- `core/model/sequence` — Expose ordered interactions, participant identities and branching structure independently of notation and rendering.
- `core/layout/sequence` — Place sequence events, lifelines and enclosing fragments through the public family layout contract.

### Modified Capabilities

## Impact

Analysis depends on analyze-plantuml-components for PlantUML source contracts. Rendering also depends on render-component-diagrams for selection, measurement, scene and exporters.
