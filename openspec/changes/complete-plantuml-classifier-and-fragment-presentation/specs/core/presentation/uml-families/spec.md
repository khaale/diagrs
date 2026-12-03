## ADDED Requirements

### Requirement: Render PlantUML classifier and member presentation by role

The Class presenter SHALL render the verified default classifier spots, visibility presentation and alignment while retaining authored style overrides.

#### Scenario: Classifier spots and visibility icons

- **WHEN** a Class diagram contains classifiers with different kinds, authored or hidden spots, and fields and methods with visibility markers
- **THEN** the renderer measures and paints each supported spot and visibility glyph in the corresponding role and preserves the visible row order

#### Scenario: Stereotype and member alignment

- **WHEN** a classifier contains an authored stereotype and multiple property and method rows
- **THEN** the default presentation centers the stereotype in the header and aligns member text to a consistent left column, with authored style overrides taking precedence

#### Scenario: An Entity compartment mixes fields and styled rows

- **WHEN** an Entity compartment contains a required field and other rows, including styled prose
- **THEN** all its left-aligned text uses the required field's column and only required fields use the marker, while the next compartment sizes its own gutter

#### Scenario: A Class Creole table has no width limit

- **WHEN** a Class legend consists of a Creole table without an applicable width limit
- **THEN** cell content uses its natural line width, with authored cell alignment and line breaks preserved
- **AND** an applicable authored width can wrap the cells
