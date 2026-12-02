## ADDED Requirements

### Requirement: Residual Class classifier syntax

The PlantUML frontend SHALL analyze and render classifier declaration and member forms established by the pinned compatibility inventory. Analysis SHALL preserve classifier identity, source origins and the distinction between typed members and authored display rows.

#### Scenario: An accepted Class block combines typed and display syntax

- **WHEN** a Class block combines a verified residual classifier or member form with existing typed members
- **THEN** inspection preserves the authored origins and typed facts, and the renderer retains authored row order and visible text

### Requirement: Residual Object endpoint syntax

The PlantUML frontend SHALL resolve qualified Object endpoints and preserve direction, quoted multiplicities and endpoint decorations for the forms established by the pinned compatibility inventory.

#### Scenario: An Object relation names scoped instances

- **WHEN** an accepted Object relation uses scoped instance names and a verified directional or decorated form
- **THEN** the relation resolves to the intended instances, and rendering places labels and markers at their semantic endpoints

#### Scenario: A malformed form accompanies a valid block

- **WHEN** a source file contains a malformed Class or Object form and a valid sibling block
- **THEN** the diagnostic identifies the authored range and the valid sibling remains available for inspection and rendering
