## Why

Existing UML documents rely on reusable styling, includes and document-level directives across diagram types.

## What Changes

- Implement shared features tracked in the PlantUML matrix across supported UML families.
- Give diagrams without authored styling a built-in light theme shared across family presenters.
- Extend the tested preprocessor subset as required by unchanged inputs and bundled library and theme cases.

## Capabilities

### New Capabilities

- `notations/plantuml/shared-language` — Preserve the shared features of unchanged PlantUML UML documents.
- `core/presentation/default-theme` — Give unstyled diagrams a consistent, locally available appearance and preserve explicit style choices.

## Impact

Uses the input permission policy and the C4 compatibility fixtures. Can proceed alongside additional UML families.
