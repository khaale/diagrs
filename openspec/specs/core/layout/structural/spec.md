# core/layout/structural Specification

## Purpose
Place structural views with hierarchical containers, constrained ports and cross-boundary routes.

## Requirements

### Requirement: Compound placement

Graph layout SHALL return container and element bounds, port and label positions and edge routes keyed by view identity.

The measured graph SHALL identify parent occurrences, port owners, edge endpoint occurrences, measured node and label sizes, and the strength, scope and origin of each authored constraint. For a model-backed occurrence, the view SHALL provide a lookup from its occurrence ID to its semantic element or relationship and source origin.

#### Scenario: Connection between packages

- **WHEN** a labeled edge joins ports on specified sides of two nested containers
- **THEN** its route terminates at the specified ports on the container boundaries and the label clears the endpoint nodes.

#### Scenario: Visible component inventory

- **WHEN** a caller lays out a view containing a selection of components, including a nested component with a connected port
- **THEN** the caller can enumerate the visible model-backed occurrences, resolve the nested component and the cross-boundary edge to their model IDs and source spans, and repeat those lookups after switching engines.

### Requirement: Directional hints

The structural view SHALL carry hidden directional links into graph layout as placement preferences.

#### Scenario: Satisfiable hidden link

- **WHEN** the only order hint places A to the left of B and the selected engine supports it
- **THEN** A is placed left of B and the link emits no visible edge stroke.
