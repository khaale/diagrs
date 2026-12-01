# core/presentation/default-theme Specification

## Purpose
Give supported diagrams a consistent default appearance with authored overrides.

## Requirements

### Requirement: Built-in presentation theme

The default family presenters SHALL render unstyled input with a common built-in light theme. Defaults SHALL cover the canvas, labels, group boundaries, elements and connections. Each explicit supported source style SHALL override the corresponding default property.

#### Scenario: Open an unstyled diagram

- **WHEN** a caller renders either an unstyled nested component diagram or an unstyled sequence diagram with an alternative fragment
- **THEN** the exported scene has a light canvas, legible headings and labels, and distinguishable groups and elements in SVG and PNG without fetching a theme.

#### Scenario: Override one property

- **WHEN** the document specifies a supported component fill color
- **THEN** the component uses that fill and inherits the theme's remaining properties, including the text metrics used for placement.
