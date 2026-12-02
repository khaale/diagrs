## Why

The portal replay still rejects block endings and multiline Sequence notes that render with Java PlantUML 1.2026.2. These failures occur in document framing and lexical preprocessing.

## What Changes

Support the verified UML closing forms and the `!!!` multiline form used in Sequence notes. Preserve source origins and valid siblings. Verify raw data boundaries and pinned Java behavior before extending any aliases.

## Capabilities

- `notations/plantuml/source-analysis`
