## Purpose

Render placed diagrams to vector and raster artifacts using shared text geometry and computed styles.

## ADDED Requirements

### Requirement: Consistent export

The library SHALL export SVG and PNG from the same scene using the view's computed styles and measured line breaks.

#### Scenario: Styled multiline label

- **WHEN** a component with a style override and a wrapped Cyrillic label is exported to both formats
- **THEN** the override is applied and both artifacts preserve the measured line breaks.
