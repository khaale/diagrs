## ADDED Requirements

### Requirement: Preserve verified PlantUML ELK label and container layout

The built-in ELK layout for PlantUML SHALL use measured edge labels and keep container headings readable while applying the qualified compound placement profile.

#### Scenario: An ELK graph includes nested containers with headings and labeled links

- **WHEN** a PlantUML diagram selects ELK and qualifies for the verified compound profile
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
