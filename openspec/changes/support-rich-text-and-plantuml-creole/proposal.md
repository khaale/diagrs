## Why

Today a sequence message can retain the address behind a link while losing its underline, type size and clickable region on export. A list or table can also change the space a note needs. These effects matter across notations and layout engines.

## What Changes

- Implement the full documented Creole dialect of the pinned Java PlantUML 1.2026.2 in text-bearing positions supported by each diagram family. Publish an executable feature inventory with upstream and diagrs results.
- Introduce a public, notation-independent representation for rich text, shared measurement and placement in existing presenters and layouts. Keep source syntax, readable names and catalog identities available to analysis clients.
- Exercise the contract from an independent frontend fixture. Future Mermaid and D2 adapters can supply Markdown-derived labels through the same public path. Their production parsers and upstream compatibility claims belong to their own frontend changes.

## Capabilities

- `core/presentation/rich-text` — Structured label content, inspection, measurement, placement and export.
- `notations/plantuml/creole` — Source-linked Creole parsing, resource handling and conformance.

## Impact

Builds on shared PlantUML features, C4 presentation, both layout engines and paired gallery previews. Existing plain labels, presenter overrides and analysis-only consumers continue to work. A note's attachment to a diagram element remains a family placement responsibility.
