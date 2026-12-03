## ADDED Requirements

### Requirement: PlantUML-compatible JSON table presentation

The PlantUML JSON renderer SHALL present objects as ordered key and value rows and arrays as ordered value rows. Nested collections SHALL be linked from their parent row to their own table. Display text SHALL follow the pinned renderer for decoded strings, typed scalar markers and empty collections. Numeric display SHALL preserve the authored numeric token without conversion to floating point.

#### Scenario: Mixed scalars and nested tables

- **WHEN** JSON contains escaped Unicode text, a large integer, booleans, null, the string `"null"`, and nested empty and non-empty collections
- **THEN** SVG and PNG show readable ordered rows and visible links to nested tables, exact numeric text, and distinct boolean, null and string display
- **AND** typed inspection preserves authored values, source spans and collection kinds
