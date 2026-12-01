## ADDED Requirements

### Requirement: Notation-independent rich documents

Core presentation SHALL accept structured block and inline content through a public API, retain source associations and expose readable text separately from authored markup. Analysis SHALL preserve semantic identities and work without graphics.

#### Scenario: Equivalent formatting from independent frontends

- **WHEN** PlantUML and a consumer-owned frontend supply the same visible label with one italic word using different delimiters
- **THEN** their rich content and readable text agree, their authored spans resolve to the respective sources, and the same presenter handles both through public registration.

### Requirement: Measure once for the chosen width and share positioned content

The shared text service SHALL measure resolved inline styles, nested blocks and embedded assets before placement. Layout engines SHALL receive dimensions keyed by label occurrence. SVG and PNG SHALL use the positioned content measured for the final width.

#### Scenario: A size override changes the space required

- **WHEN** a caller changes a single word to a larger font in a constrained multiline label and runs the default and a substitute layout engine
- **THEN** both receive the updated measured bounds, each preserves the occurrence ID, and the glyphs, decorations and line breaks in both exports fit those bounds.

#### Scenario: A formatted table in a note

- **WHEN** a note contains a two-column table with a multiline cell, an inline image and a hyperlink
- **THEN** its measured extent contains all rows and columns, both exports preserve the reviewed cell and text arrangement, and the permitted SVG link region covers its visible label.
