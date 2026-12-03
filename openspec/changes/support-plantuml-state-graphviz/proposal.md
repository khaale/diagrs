## Why

PlantUML State currently renders with ELK. Both Graphviz modes reject State, so a conventional comparison is unavailable even though pinned Java PlantUML uses DOT on the audited state diagram.

## What Changes

Evaluate the shared Graphviz adapter for State diagrams and expose explicit conventional layout when the verified cases pass. Base any default change on measured placement and visual comparison. Preserve explicit ELK.

## Capabilities

- `core/layout/engine-selection`
