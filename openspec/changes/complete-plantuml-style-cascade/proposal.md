## Why

The shared-feature matrix records gaps in Style blocks and precedence, Skin parameters. This change tracks closure against PlantUML 1.2026.2.

## What Changes

Inventory pinned style selectors and skin parameters by property and affected family. Cover precedence, inheritance, inline overrides and properties affecting measurement or geometry. Start with the existing architecture fixture.

Cover the connector stroke styles accepted by pinned PlantUML for each implemented diagram family. Verify default and explicit styles, color and thickness combinations, and hidden links that still constrain layout.

## Capabilities

- `notations/plantuml/style-cascade` — Style selectors and skin parameters.

## Impact

After the initial wave. Coordinate glyph and measurement contracts with UML and Creole; avoid simultaneous edits to the same presenters.
