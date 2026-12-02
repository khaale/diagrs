## Why

Pinned PlantUML 1.2026.2 accepts compact style declarations, sheet variables and additional style roles that still differ in diagrs. This follow-up holds the reproductions deferred at the close of the verified style cascade stage.

## What Changes

- Accept tested compact style statements and sheet-local variables through the shared stylesheet parser with authored ranges.
- Apply pinned typography to existing stereotype labels, including the applicable legacy font aliases.
- Paint the authored State composite body independently of the heading and contour.

## Capabilities

- `notations/plantuml/style-cascade` — Extend the verified style authoring forms and host coverage.

## Impact

Depends on the verified Style Cascade stage. Existing diagram syntax, semantic identities, endpoints and resource permissions remain the baseline for the follow-up.
