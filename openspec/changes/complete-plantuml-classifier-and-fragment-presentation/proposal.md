## Why

Class diagrams omit default classifier spots and print authored member visibility as text. Several stereotype and member rows have inconsistent alignment. Sequence fragment guards can wrap even when the frame has room for a single line.

Unstyled Sequence frames fill their interior, and lifeline activations can obscure the outline where they cross it.

Sequence message labels wrap at an implicit width and can widen a single gap even when the message spans several idle lifelines.

## What Changes

Match the verified PlantUML 1.2026.2 defaults by text and glyph role in the Class and Sequence presenters. Keep authored style overrides and source-linked inspection data. Measure the final text and glyphs before layout.

Use the natural width of each authored message line and reserve a clear interval within the message span. Preserve explicit wrapping and activation clearance.

## Capabilities

- `core/presentation/uml-families`
- `core/layout/sequence`
