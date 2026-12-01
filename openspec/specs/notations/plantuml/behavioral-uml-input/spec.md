# notations/plantuml/behavioral-uml-input Specification

## Purpose
Expose Activity, State and Timing diagrams for programmatic analysis.

## Requirements

### Requirement: Activity input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Activity diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Activity fixture

- **WHEN** an analysis-only consumer opens unchanged input containing branches and joins in current activity syntax and equivalent supported control flow in the legacy syntax
- **THEN** a consumer can traverse activities, guards, branch targets and joins with source spans for both syntax forms.

### Requirement: State input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for State diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged State fixture

- **WHEN** an analysis-only consumer opens unchanged input containing nested states and a transition with an event, guard and action
- **THEN** a consumer queries state containment and the ordered transition facts with both resolved endpoints.

### Requirement: Timing input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Timing diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Timing fixture

- **WHEN** an analysis-only consumer opens unchanged input containing two lifelines with named states, explicit times, state changes and a message
- **THEN** a consumer queries ordered changes by lifeline, the times and the communication endpoints with their source spans.
