## Why

PlantUML normally uses Graphviz dot for structural UML. The existing native Graphviz adapter is opt-in and depends on system libraries and plugins, so ELK was the initial default in diagrs. A Rust implementation can provide conventional layout without the host dependency.

## What Changes

Reuse the native Graphviz adapter's DOT writer and placement decoder with the pinned `graphviz-pure` Rust backend. Preserve explicit native Graphviz selection and provide a distinct Rust engine identifier for comparisons. Include the Rust backend on supported native hosts and in the browser build.

Use Rust Graphviz as the PlantUML structural default on hosts that ship it, including for nested graphs. Honor explicit engine selection and preserve cubic Graphviz routes and existing ELK polylines. Report layout failures from the chosen engine.

## Capabilities

- `core/layout/structural` — conventional structural layout and compatibility evaluation.
- `core/layout/engine-selection` — PlantUML host default and authored ELK selection.

## Impact

Follow Visibility and Grouping and representative structural syntax coverage. Keep the work sequential on the same branch. State, structured data, Sequence, Activity and Timing retain their family-specific layout paths.
