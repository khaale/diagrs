# core/presentation/process Specification

## Purpose
Render supported process diagrams using their authored view geometry.

## Requirements

### Requirement: Render an authored BPMN view

The registered rendering pipeline SHALL accept supported BPMN XML and render the selected diagram plane through the shared scene to SVG and PNG, preserving authored relative placement, routes, labels and process references.

#### Scenario: Modeler export with two branches

- **WHEN** a caller renders the analysis fixture containing DI for events, a task, an exclusive gateway and its outgoing flows
- **THEN** both formats display distinguishable event, task and gateway symbols with directed flows following the authored waypoint order, and scene occurrences resolve to their semantic IDs and source.

#### Scenario: Select a view

- **WHEN** two diagrams show the same process with different authored coordinates
- **THEN** the default render uses the first diagram, explicit selection renders the requested view, and an unknown view yields an actionable diagnostic.

#### Scenario: Process without a diagram plane

- **WHEN** the same process has no DI
- **THEN** rendering reports the missing authored view and process inspection still succeeds.
