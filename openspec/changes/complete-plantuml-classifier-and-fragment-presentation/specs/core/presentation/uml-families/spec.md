## ADDED Requirements

### Requirement: Render PlantUML classifier and member presentation by role

The Class presenter SHALL render the verified default classifier spots, visibility presentation and alignment while retaining authored style overrides.

#### Scenario: Classifier spots and visibility icons

- **WHEN** a Class diagram contains classifiers with different kinds, authored or hidden spots, and fields and methods with visibility markers
- **THEN** the renderer measures and paints each supported spot and visibility glyph in the corresponding role and preserves the visible row order

#### Scenario: Stereotype and member alignment

- **WHEN** a classifier contains an authored stereotype and multiple property and method rows
- **THEN** the default presentation centers the stereotype in the header and aligns member text to a consistent left column, with authored style overrides taking precedence
