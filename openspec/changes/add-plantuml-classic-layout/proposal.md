## Why

PlantUML normally uses Graphviz dot for structural UML. diagrs currently uses ELK for both ordinary structural input and explicit ELK requests. A second backend would let the PlantUML host use conventional graph placement for ordinary input and honor an explicit ELK pragma.

## What Changes

Add an optional native structural layout adapter that dynamically loads Graphviz and calls its `dot` engine through the C API. Use the same measured graph and placed geometry contracts as ELK. Evaluate suitability as the PlantUML host default against pinned conventional and ELK comparisons before switching the default.

Preserve Graphviz's cubic edge geometry in the first version of the adapter and retain polyline support for ELK and existing callers.

## Capabilities

- `core/layout/structural` — conventional structural layout and compatibility evaluation.
- `core/layout/engine-selection` — PlantUML host default and authored ELK selection.

## Impact

Follow Visibility and Grouping and representative structural syntax coverage. Keep the work sequential on the same branch. Structured data, Sequence, Activity and Timing retain their family-specific layout paths.
