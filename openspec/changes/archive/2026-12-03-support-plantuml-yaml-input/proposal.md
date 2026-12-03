## Why

The current PlantUML frontend rejects YAML diagram delimiters before analysis.

## What Changes

Add basic YAML diagrams through the existing data family, portable inspection and render pipeline. Preserve authored mapping order and block-local diagnostics. Support mixed CLI pipe output alongside UML and JSON or Files.

Give YAML and JSON the same PlantUML-compatible structured data presentation. Use compact tables, with a connection from each collection-valued row to its nested table. Preserve the existing Files presentation.

Complete the verified PlantUML YAML compatibility cases for bare percent values, bracket-prefixed text in block keys and list items, and the legacy YAML closing marker. Keep these extensions at the PlantUML input boundary.

## Capabilities

- `notations/plantuml/yaml-input`
- `notations/plantuml/files-and-json` — JSON presentation compatibility.

## Impact

Follow the PlantUML compatibility implementation order in the roadmap. Compare against pinned PlantUML 1.2026.2 with original synthetic fixtures.
