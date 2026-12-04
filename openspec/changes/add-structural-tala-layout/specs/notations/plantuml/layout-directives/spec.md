## ADDED Requirements

### Requirement: Diagrs engine selection in PlantUML comments

The PlantUML frontend SHALL support a standalone line comment of the form `' @diagrs engine <name>` in the initial UML diagram header. A standard layout pragma in the header MAY appear on either side of the selector. Both selections SHALL apply only to their own diagram block.

#### Scenario: Shared PlantUML source with two engine choices

- **WHEN** a supported diagram starts with `!pragma layout elk` and `' @diagrs engine tala`
- **THEN** a compatible diagrs host with TALA and no caller override selects TALA for that block, and Java PlantUML continues to render the same block with ELK.

#### Scenario: Mixed CLI batch

- **WHEN** a normal CLI invocation renders a batch containing a TALA comment selector and an ELK-only sibling diagram
- **THEN** the first selects TALA and the sibling selects ELK with the same output order and status as separate renders.

#### Scenario: Literal content

- **WHEN** an engine-looking directive is present inside an ordinary note, a code literal or a PlantUML block comment
- **THEN** it retains its existing lexical behavior without selecting an engine.

### Requirement: TALA hints within a PlantUML package

The frontend SHALL accept the standalone comments `' @diagrs tala near <package-alias>`, `' @diagrs tala direction <up|down|left|right>` and `' @diagrs tala position left=<integer> top=<integer>` in the initial comments inside a package block. The containing authored package SHALL be the implicit subject. The target alias of `near` SHALL resolve within the current diagram. Hints SHALL affect layout only when TALA is selected.

#### Scenario: Unaliased nested package

- **WHEN** a nested package without an alias begins with `' @diagrs tala near presentation`
- **THEN** the TALA input receives a proximity hint from that nested package to the resolved `presentation` package.

#### Scenario: Invalid TALA hint

- **WHEN** TALA is selected and a package hint is malformed, repeated for the same property, or has an unresolved or ambiguous target
- **THEN** the layout reports a diagnostic at the authored directive. A render of the same block with a compatible ELK or DOT engine ignores the TALA directive.

#### Scenario: Original Java rendering

- **WHEN** a valid PlantUML diagram with a standard layout pragma is rendered by Java with and without diagrs layout directives
- **THEN** visible geometry, text and pixels remain identical.
