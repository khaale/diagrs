# notations/plantuml/data-highlights Specification

## Purpose
TBD - created by archiving change support-plantuml-data-highlights. Update Purpose after archive.

## Requirements

### Requirement: Render selected PlantUML YAML and JSON rows

The PlantUML data renderer SHALL resolve the verified authored highlight paths and apply their visible row paint while preserving typed contents and source locations.

#### Scenario: An authored nested highlight

- **WHEN** a YAML or JSON block includes a verified highlight path under a nested mapping or indexed sequence
- **THEN** the selected row is visually distinct in SVG and PNG, and unrelated rows keep their normal paint

#### Scenario: An exact path selects a row

- **WHEN** a column-zero directive names an exact case-sensitive key or zero-based sequence index, optionally under slash-separated ancestors
- **THEN** the matched row receives the default highlight background and unmatched paths leave the view unchanged

#### Scenario: Authored highlight paint

- **WHEN** the declared highlight style supplies a verified background or font color, optionally selected by the first matching directive's stereotype
- **THEN** the row uses the corresponding authored paint while other rows and table separators retain their styles

#### Scenario: Data and framing remain intact

- **WHEN** standalone data contains authored comments, strings with highlight-like text, or YAML block scalar content
- **THEN** payload facts and source spans retain their meanings and malformed data still allows valid sibling diagrams to render
