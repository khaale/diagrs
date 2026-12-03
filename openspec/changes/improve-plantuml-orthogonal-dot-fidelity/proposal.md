## Why

Conventional PlantUML loses authored node and rank spacing before DOT layout. In a layered orthogonal graph with hidden ordering links, some branches end up on different sides and some visible connectors approach their targets against the authored direction.

## What Changes

Preserve verified PlantUML `nodesep` and `ranksep` in the shared DOT path. Compare the ordering and ranking inputs with pinned Java PlantUML and adopt a verified mapping where it improves the composition of the reported case and independent controls. Keep the existing engine selection policy.
