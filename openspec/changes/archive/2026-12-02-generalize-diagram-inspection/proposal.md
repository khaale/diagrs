## Why

Portable inspection currently projects the built-in PlantUML AST and two built-in models in the facade. A downstream notation or family can already return typed models, but has no corresponding portable inspection extension point.

## What Changes

Expose family-owned semantic projectors and frontend-owned syntax projectors through the public composition API. Preserve the existing typed model queries and analysis-only build.

## Capabilities

- `core/analysis/inspector-registration`

## Impact

See the [implementation dependencies](../../../../docs/roadmap.md#openspec-implementation-order) and the [inspection boundary](../../../../docs/architecture.md#inspection-across-notations-and-families).
