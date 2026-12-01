## Purpose

Allow applications to draw diagram families with their chosen appearance and consume the resulting scene in different outputs.

## ADDED Requirements

### Requirement: Independent presentation and output adapters

The library SHALL allow a caller to supply a family presenter that prepares measurements and builds a scene from compatible placed geometry. A caller SHALL be able to consume that scene directly or register an output adapter that uses its public primitives, text placement and occurrence associations.

#### Scenario: An external presenter adds a text band

- **WHEN** a caller supplies a structural presenter that adds a second label band to a component
- **THEN** the selected layout engine receives a measured box that includes the band, and the existing SVG exporter paints the band at its placed position.

#### Scenario: A new output consumes a completed scene

- **WHEN** a caller passes the same completed scene to the SVG exporter and a caller-supplied output adapter
- **THEN** both can use the scene's paint order and placed text directly and neither needs to invoke the notation frontend or repeat layout.
