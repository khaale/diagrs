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

### Requirement: Conventional structural layout

Compatible hosts SHALL offer a conventional structural layout backend alongside ELK. Both SHALL accept the measured structural graph and return placed geometry keyed by the original occurrence IDs.

The portable conventional backend SHALL use Rust Graphviz and the same measured DOT input and placed geometry decoding as the native Graphviz adapter. A supported host SHALL be able to run the portable backend without a system Graphviz installation.

#### Scenario: Compare two engines on one measured view

- **WHEN** a caller renders the same supported nested graph with conventional layout and ELK
- **THEN** both layouts retain containment, semantic endpoints and explicit port anchors and can be exported through the same SVG and PNG path

#### Scenario: Compare two Graphviz implementations

- **WHEN** a caller renders the same supported measured view with the native and Rust Graphviz engines
- **THEN** both preserve occurrence identities, constraints and semantic attachments through the shared scene

### Requirement: Preserve cubic connector routes

The structural layout contract SHALL carry cubic connector routes as well as polylines. The Graphviz adapter SHALL preserve the layout engine's cubic control points through coordinate conversion. The structural presenter SHALL paint cubic routes through the shared scene and orient endpoint decorations using the corresponding curve tangents.

#### Scenario: Export a curved Graphviz edge

- **WHEN** Graphviz places an edge with non-collinear cubic control points and a visible endpoint decoration
- **THEN** the SVG and PNG preserve the curve, semantic direction, endpoint anchor and decoration orientation
- **AND** an ELK polyline on the same view remains renderable through the same exporters

### Requirement: Preserve verified PlantUML structural layout constraints

The PlantUML structural Graphviz adapter SHALL preserve the diagram rank axis, local relationship directions, supported disconnected placement and authored orthogonal routing.

#### Scenario: Mixed local directions

- **WHEN** a diagram contains both horizontal and vertical relationships, including within a nested group
- **THEN** a local relationship hint applies to its endpoints and preserves the diagram's default or authored rank axis

#### Scenario: Disconnected classifiers

- **WHEN** a PlantUML classifier grid qualifies for conventional disconnected placement
- **THEN** the renderer places it in multiple ranks and lanes using layout-only constraints with no additional semantic relationships or visible routes

#### Scenario: Orthogonal links and actor anchors

- **WHEN** a PlantUML block requests orthogonal routing or contains a vertical link from an actor with an external caption
- **THEN** routing respects the authored style and uses the lower actor attachment for a vertical departure without crossing the caption, while explicit ports and lateral hints remain available

### Requirement: Preserve verified PlantUML inputs to conventional DOT layout

The PlantUML structural pipeline SHALL carry verified authored spacing and directional constraints into conventional DOT layout.

#### Scenario: Orthogonal graph with authored spacing

- **WHEN** a PlantUML block supplies verified node and rank spacing for conventional layout
- **THEN** the DOT backend receives those distances with explicit caller options taking precedence

#### Scenario: Visible and hidden directional relations

- **WHEN** a PlantUML graph contains visible and hidden directional relations in the verified conventional profile
- **THEN** both DOT backends apply the same verified ranking inputs and keep hidden relations out of the rendered scene
