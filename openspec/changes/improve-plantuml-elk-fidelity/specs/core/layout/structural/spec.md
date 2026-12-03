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

#### Scenario: Heading clearance would introduce avoidable turns

- **WHEN** routing around a package heading adds avoidable turns to a relation in the prepared placement
- **THEN** routing can keep a simpler path by relaxing heading clearance when the heading remains readable and the path preserves authored attachments and avoids protected content

#### Scenario: An explicitly selected Component graph carries authored constraints

- **WHEN** a PlantUML Component diagram selects built-in ELK and has authored spacing, fixed ports, hidden ranking links or required endpoint attachments
- **THEN** the common preparation applies those constraints while preserving semantic endpoint order
- **AND** if geometry requires compatibility recovery, the result reports the reason
