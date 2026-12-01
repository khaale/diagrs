## Purpose

Place structural views with hierarchical containers, constrained ports and cross-boundary routes.

## ADDED Requirements

### Requirement: Compound placement

Graph layout SHALL return container and element bounds, port and label positions and edge routes keyed by view identity.

#### Scenario: Connection between packages

- **WHEN** a labeled edge joins ports on specified sides of two nested containers
- **THEN** its route terminates at the specified ports on the container boundaries and the label clears the endpoint nodes.

### Requirement: Directional hints

The structural view SHALL carry hidden directional links into graph layout as placement preferences.

#### Scenario: Satisfiable hidden link

- **WHEN** the only order hint places A to the left of B and the selected engine supports it
- **THEN** A is placed left of B and the link emits no visible edge stroke.
