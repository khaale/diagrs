## Why

The module map describes how an external Rust crate can add a family and render it. Exercising those boundaries before implementing the PlantUML frontend lets us discover missing public constructors, unwanted graphics dependencies and lost source identities while the contracts are still small.

## What Changes

- Introduce the Cargo workspace and the portions of core, graphics and the facade needed for analysis and rendering of a caller-defined family.
- Keep a separate consumer crate in the workspace as a regression test. Its tiny notation, typed model, presenter, layout engines and in-memory exporter exercise the same interfaces available to downstream users.
- Verify analysis-only inventory lookup, end-to-end rendering with a per-call engine override, and usable analysis when layout is unavailable.

## Capabilities

### New Capabilities

- `core/composition/consumer-pipeline` — Compose and observe a source-to-artifact pipeline for a caller-defined family through the public Rust API.

## Impact

Follows `establish-plantuml-baseline`. Supplies the first executable contracts and reusable consumer to `analyze-plantuml-components` and `render-component-diagrams`. Production notation support, backend selection and file encoders stay with their respective milestones.
