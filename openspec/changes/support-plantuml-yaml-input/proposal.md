## Why

The current PlantUML frontend rejects YAML diagram delimiters before analysis.

## What Changes

Add basic YAML diagrams through the existing data family, portable inspection and render pipeline. Preserve authored mapping order and block-local diagnostics. Support mixed CLI pipe output alongside UML and JSON or Files.

## Capabilities

- `notations/plantuml/yaml-input`

## Impact

Follow the PlantUML compatibility implementation order in the roadmap. Compare against pinned PlantUML 1.2026.2 with original synthetic fixtures.
