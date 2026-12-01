# core/presentation/scene-rendering Specification

## Purpose
Allow applications to draw diagram families with their chosen appearance and consume the resulting scene in different outputs.

## Requirements

### Requirement: Independent presentation and output adapters

The library SHALL allow a caller to supply a family presenter that prepares measurements and builds a scene from compatible placed geometry. A caller SHALL be able to consume that scene directly or register an output adapter that uses its public primitives, text placement and occurrence associations.

#### Scenario: An external presenter adds a text band

- **WHEN** a caller supplies a structural presenter that adds a second label band to a component
- **THEN** the selected layout engine receives a measured box that includes the band, and the existing SVG exporter paints the band at its placed position.

#### Scenario: A new output consumes a completed scene

- **WHEN** a caller passes the same completed scene to the SVG exporter and a caller-supplied output adapter
- **THEN** both can use the scene's paint order and placed text directly and neither needs to invoke the notation frontend or repeat layout.

### Requirement: Family-safe rendering and source associations

The facade SHALL allow a consumer to register a presenter and layout engine for an externally defined family. It SHALL diagnose a missing or incompatible rendering stage while keeping the typed analysis result queryable. Model-backed scene items SHALL identify their view occurrence so that an application can navigate to the semantic object and its origin.

#### Scenario: Render an external family

- **WHEN** a consumer registers a presenter and compatible engine for its test family, draws existing scene primitives and selects an installed exporter
- **THEN** the exporter consumes that scene through its usual contract. Selecting an incompatible engine for that family instead yields a diagnostic identifying the family and selected engine, with a source location when available.

#### Scenario: Select a painted relation

- **WHEN** an application selects the stroke of an authored relation
- **THEN** it can follow the stroke's occurrence to the relation and its source command. A decorative primitive can omit an occurrence.

#### Scenario: Appearance changes affect measurement

- **WHEN** a presenter increases the label font size or reserves space for a badge
- **THEN** the measured input reflects the new dimensions before placement, while a fill-only change can be painted using existing geometry.
