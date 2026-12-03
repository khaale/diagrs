## ADDED Requirements

### Requirement: Metadata suppression in SVG pipes

The PlantUML CLI SHALL accept `-nometadata` with SVG pipe rendering and emit valid SVG outputs in input order without embedded source metadata.

#### Scenario: Metadata-free SVG batch

- **WHEN** a caller supplies two supported UTF-8 blocks to `diagrs plantuml -pipe -tsvg -charset UTF-8 -nometadata`
- **THEN** the process exits successfully and stdout contains exactly two valid SVG documents in source order without embedded source metadata
