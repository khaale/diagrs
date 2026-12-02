## ADDED Requirements

### Requirement: Compact stylesheet authoring

The PlantUML style parser SHALL accept the pinned compact declarations and sheet-local variables covered by the follow-up fixtures and preserve authored ranges.

#### Scenario: Compact symbol rule

- **WHEN** a style block defines a variable and uses it in an inline component rule containing two properties
- **THEN** the matching component uses both effective values and each property retains its authored origin

### Requirement: Scoped stereotype and composite body paint

The renderer SHALL apply the pinned style to the existing stereotype and State body hosts covered by the follow-up fixtures.

#### Scenario: Stereotype label

- **WHEN** a supported stereotype font setting applies to a rendered stereotype
- **THEN** that label uses the winning measured font and ink while the declaration retains its authored identity

#### Scenario: State composite body

- **WHEN** an existing State composite supplies an applicable body background
- **THEN** SVG and PNG paint the body below the heading inside the contour while retaining the nested states and transition endpoints
