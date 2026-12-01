## ADDED Requirements

### Requirement: Documented PlantUML Creole dialect

The frontend SHALL accept unchanged Creole in the text contexts supported by the pinned Java release and an implemented diagram family. It SHALL preserve authored structure, plain-text meaning, visible style and block structure. The conformance inventory SHALL cover all documented sections and variations, including legacy tags, icons, escapes, examples in the appendices and context-dependent literal behavior.

#### Scenario: Nested emphasis, escapes and literal code

- **WHEN** an input mixes nested styles, escaped delimiters, strike, wave and code containing markup characters
- **THEN** the inspected runs and exported appearance match the reviewed Java interpretation, literal characters remain visible and each construct has an authored origin.

#### Scenario: Structural and sequence contexts

- **WHEN** equivalent content appears in a component label, sequence message, note or title supported upstream
- **THEN** the applicable inline and block constructs reach the shared presentation path, preserve the owning occurrence, and have paired upstream and diagrs gallery evidence.

#### Scenario: Unclosed or invalid markup

- **WHEN** a fixture contains malformed markup followed by a valid label or sibling diagram
- **THEN** the frontend follows the pinned oracle's literal or error behavior for that context, locates any diagnostic and preserves recoverable content.

### Requirement: Links and embedded resources

The frontend SHALL distinguish a navigation target from an embedded resource request. Styled labels and link targets SHALL remain inspectable independently of permission to read an image.

#### Scenario: An image and hyperlink in the same note

- **WHEN** the note contains an HTTPS hyperlink and a remote image with all read grants off
- **THEN** analysis retains the target and display text, the image produces a located denial with zero resolver calls, and no render or inspection call navigates to the hyperlink. Enabling only the corresponding resource grant allows a supplied image snapshot to contribute its scaled dimensions.
