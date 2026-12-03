## ADDED Requirements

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
