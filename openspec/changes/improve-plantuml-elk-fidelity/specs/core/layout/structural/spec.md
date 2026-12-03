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
