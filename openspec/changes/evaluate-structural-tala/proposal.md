## Why

Architecture graphs with nested groups and links in several directions may benefit from TALA's placement and orthogonal routing. The Rust reference also exposes routing with fixed node positions, which can be evaluated independently of placement.

## What Changes

- Prototype full TALA layout and TALA routing over ELK placement on the same measured structural graphs.
- Compare both variants with current ELK and Rust Graphviz using the shared diagrs presenter and exporters.
- Record geometry quality, constraint handling, reproducibility, timing, and host requirements before deciding whether to expose either variant as a supported engine.
- Reproduce the applicable D2 preparation, candidate selection, and route refinement rules in both TALA variants and compare them with the minimal adapter.

## Capabilities

### Modified Capabilities

- `core/layout/structural`: Evaluate two TALA integration modes on measured structural views.
