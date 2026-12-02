## ADDED Requirements

### Requirement: Conventional structural layout

Compatible hosts SHALL offer a conventional structural layout backend alongside ELK. Both SHALL accept the measured structural graph and return placed geometry keyed by the original occurrence IDs.

#### Scenario: Compare two engines on one measured view

- **WHEN** a caller renders the same supported nested graph with conventional layout and ELK
- **THEN** both layouts retain containment, semantic endpoints and explicit port anchors and can be exported through the same SVG and PNG path

### Requirement: Preserve cubic connector routes

The structural layout contract SHALL carry cubic connector routes as well as polylines. The Graphviz adapter SHALL preserve the layout engine's cubic control points through coordinate conversion. The structural presenter SHALL paint cubic routes through the shared scene and orient endpoint decorations using the corresponding curve tangents.

#### Scenario: Export a curved Graphviz edge

- **WHEN** Graphviz places an edge with non-collinear cubic control points and a visible endpoint decoration
- **THEN** the SVG and PNG preserve the curve, semantic direction, endpoint anchor and decoration orientation
- **AND** an ELK polyline on the same view remains renderable through the same exporters
