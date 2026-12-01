## Why

The component inventory now planned for analysis should also produce readable, interchangeable vector and raster output for the same document.

## What Changes

- Resolve styles and measure labels before layout.
- Expose configurable family-specific layout engines.
- Allow applications to supply a family presenter, raster backend or output adapter independently.
- Export the same placed scene as SVG and PNG.

## Capabilities

### New Capabilities

- `core/presentation/scene-rendering` — Compose a family presenter, measured layout, scene and output adapters through the public library API.

- `core/layout/engine-selection` — Allow applications to configure, select and supply family-specific layout implementations through the library.
- `core/layout/structural` — Place structural views with hierarchical containers, constrained ports and cross-boundary routes.
- `formats/svg-png-export` — Render placed diagrams to vector and raster artifacts using shared text geometry and computed styles.

### Modified Capabilities

## Impact

Depends on `analyze-plantuml-components` and builds on the render contracts from `exercise-pipeline-contracts`. Supplies full layout selection, text measurement, structural placement, an expanded scene and production exporters for the sequence milestone.
