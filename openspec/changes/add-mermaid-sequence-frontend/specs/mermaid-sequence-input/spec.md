## Purpose

Analyze Mermaid sequence source through the shared sequence model while preserving notation-specific syntax.

## ADDED Requirements

### Requirement: Paired sequence semantics

The Mermaid frontend SHALL expose its own AST and lower supported participants, messages and alternative branches into the shared sequence model with source origins.

#### Scenario: Equivalent interaction

- **WHEN** a caller analyzes paired Mermaid and PlantUML inputs describing the same alternative paths
- **THEN** the same query returns equivalent participant and per-branch message facts and each message navigates to its own source.

### Requirement: Shared downstream behavior

Supported Mermaid sequence views SHALL use the public sequence layout and export pipeline and report incomplete semantics for unsupported source.

#### Scenario: Unsupported event

- **WHEN** a Mermaid input mixes supported messages with an unhandled event
- **THEN** the event has a source diagnostic and the semantic result is explicitly partial.

#### Scenario: Rendering a supported sequence

- **WHEN** a caller selects the same sequence engine and SVG exporter for either notation
- **THEN** each can render the view using the shared contract.
