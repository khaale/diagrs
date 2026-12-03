## ADDED Requirements

### Requirement: Preserve verified PlantUML inputs to conventional DOT layout

The PlantUML structural pipeline SHALL carry verified authored spacing and directional constraints into conventional DOT layout.

#### Scenario: Orthogonal graph with authored spacing

- **WHEN** a PlantUML block supplies verified node and rank spacing for conventional layout
- **THEN** the DOT backend receives those distances with explicit caller options taking precedence

#### Scenario: Visible and hidden directional relations

- **WHEN** a PlantUML graph contains visible and hidden directional relations in the verified conventional profile
- **THEN** both DOT backends apply the same verified ranking inputs and keep hidden relations out of the rendered scene
