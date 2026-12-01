## Why

The component inventory now planned for analysis should also produce readable, interchangeable vector and raster output for the same document.

## What Changes

- Resolve styles and measure labels before layout.
- Expose configurable family-specific layout engines.
- Export the same placed scene as SVG and PNG.

## Capabilities

### New Capabilities

- `layout-engine-selection` — Allow applications to configure, select and supply family-specific layout implementations through the library.
- `structural-layout` — Place structural views with hierarchical containers, constrained ports and cross-boundary routes.
- `diagram-export` — Render placed diagrams to vector and raster artifacts using shared text geometry and computed styles.

### Modified Capabilities

## Impact

Depends on analyze-plantuml-components. Supplies layout selection, text measurement, placed geometry, a shared scene and exporters for the sequence milestone.
