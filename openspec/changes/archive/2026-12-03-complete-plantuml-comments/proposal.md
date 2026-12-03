## Why

The shared-feature matrix records gaps in Comments. This change tracks closure against PlantUML 1.2026.2.

## What Changes

Preserve the pinned comment and quoting rules in UML source and included UML text. Retain the authored fragments even when visible command text is discontinuous.

## Capabilities

- `notations/plantuml/comments` — Inline and multiline comments.

## Impact

Ready. Own the comment scanner in document.rs. Coordinate block framing with Files/JSON.
