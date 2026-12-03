## ADDED Requirements

### Requirement: Preserve verified PlantUML ELK label and container layout

The built-in ELK layout for PlantUML SHALL use measured edge labels and keep container headings readable while applying the qualified compound placement profile.

#### Scenario: An ELK graph includes nested containers with headings and labeled links

- **WHEN** a PlantUML diagram selects ELK through the explicit built-in Component path
- **THEN** the resulting scene retains authored containment and relationship endpoints, reserves space for the measured link labels and produces readable routes without unnecessary container expansion

#### Scenario: The graph contains explicit attachment constraints

- **WHEN** a PlantUML ELK graph contains a specified port, member-row anchor or required direction
- **THEN** layout preserves the authored attachment and constraint

#### Scenario: The same PlantUML diagram selects conventional DOT

- **WHEN** the same inputs and rendering options select native Graphviz or Rust Graphviz before and after the ELK profile change
- **THEN** the DOT layouts retain their SVG and PNG output

### Requirement: Respect PlantUML Component ELK axis, ranking and label sizing

The built-in ELK layout for explicitly selected PlantUML Component diagrams SHALL use the authored diagram orientation or the vertical default and apply the verified PlantUML rules for ranking endpoints and measuring relationship labels.

#### Scenario: Local link directions occur with or without a diagram orientation

- **WHEN** a PlantUML Component diagram selecting ELK uses a leftward or upward link direction, including one across the diagram axis
- **THEN** ELK ranks the link with the PlantUML endpoint ordering and uses the authored global orientation when present or the vertical default otherwise
- **AND** the placed and exported link retains its semantic endpoints, attachments, endpoint labels and decorations

#### Scenario: Relationship labels require width or explicit line breaks

- **WHEN** a PlantUML Component diagram selecting ELK has relationship labels with long text, explicit line breaks or an authored `maxMessageSize`
- **THEN** placement uses the measured label lines from the verified default or authored width policy and keeps the explicit line breaks in the export

### Requirement: Prepare PlantUML Component ELK graphs for readable native routes

When a PlantUML Component diagram explicitly selects built-in ELK, graph preparation SHALL apply the same verified compound sizing, measurement, ordering and note placement rules regardless of graph size or the presence of notes, while retaining authored layout constraints.

#### Scenario: A compound graph contains notes and links between packages

- **WHEN** a PlantUML Component diagram explicitly selecting built-in ELK includes labeled packages, single-target side notes attached to nodes and cross-package relations
- **THEN** ELK receives measured layout geometry and the note relationships in its initial ranked graph
- **AND** the placed diagram preserves containment, readable measured titles and labels, and authored note sides and anchors

#### Scenario: A native route intersects a package heading

- **WHEN** a native relation route in the prepared placement intersects a package heading or its title decoration
- **THEN** the heading and decoration do not require a shaft detour, while measured title containment, authored attachments, and clearance for protected content are retained

#### Scenario: An explicitly selected Component graph carries authored constraints

- **WHEN** a PlantUML Component diagram selects built-in ELK and has authored spacing, fixed ports, hidden ranking links or required endpoint attachments
- **THEN** the common preparation applies those constraints while preserving semantic endpoint order
- **AND** if geometry requires compatibility recovery, the result reports the reason

### Requirement: Preserve verified PlantUML Component ELK request structure

The explicit built-in PlantUML Component ELK adapter SHALL submit ranked relations to their closest common ELK container in source insertion order and preserve the measured geometry of nodes, relation labels and supported relation notes.

#### Scenario: Nested, parallel and disconnected relations enter Layered

- **WHEN** a graph has internal relations, relations across groups and parallel relations
- **THEN** each relation submitted to Layered is emitted once in its closest common containing group or the root
- **AND** submitted relations retain their insertion order within each container and retain their semantic endpoints in the rendered diagram

#### Scenario: Measured entity and relation label metadata enters Layered

- **WHEN** fixed-size cards or visible relation labels are prepared
- **THEN** the request carries the measured boxes with the reference leaf and edge-label placeholders and edge-level inline setting
- **AND** authored text, attachments and labels are preserved in presentation

#### Scenario: A visible relation has an authored side note

- **WHEN** a visible relation submitted to Layered has a left, right, top or bottom note, with or without a center label
- **THEN** layout reserves the measured composite envelope at the relation
- **AND** the placed note retains its authored side and presentation semantics, with scene note placement available when the reserved geometry cannot be used safely

#### Scenario: An authored unranked relation has a note

- **WHEN** a relation with an authored unranked constraint has a note
- **THEN** layout retains the ranked graph and the presenter attaches the note to the unranked relation after routing
