## Why

The shared-feature matrix records gaps in Local file includes. This change tracks closure against PlantUML 1.2026.2.

## What Changes

Resolve pinned file block selectors and named subparts through the existing granted snapshot resolver. Preserve original file offsets, relative bases and invocation chains.

## Capabilities

- `notations/plantuml/include-selection` — Local include selectors and subparts.

## Impact

Ready. Own selection and resource identities in preprocess.rs. Coordinate scanner interfaces with the comments owner.
