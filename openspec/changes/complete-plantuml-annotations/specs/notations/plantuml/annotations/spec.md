## ADDED Requirements

### Requirement: Document annotations and attached notes

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Attachment and order

- **WHEN** a fixture uses side, over, or relationship notes, including multi-target notes where accepted
- **THEN** each note retains its authored origin and targets; the visual attachment, side and order match the pinned semantics without altering semantic inventory.

#### Scenario: Document bands

- **WHEN** titles, headers, footers, legends and captions combine with alignment, markup and overrides
- **THEN** each applicable family exports the correct text, order, alignment and bounds, including on multiline input.

#### Scenario: Ordinary folded note outlines

- **WHEN** a supported PlantUML note uses the ordinary silhouette, with or without an authored fill or attachment
- **THEN** SVG and PNG show a folded top-right corner and readable note text, preserving the effective fill, the authored origin and the attachment's connector policy.
- **AND** ordinary Sequence notes omit attachment connectors and the supported authored `rnote` and `hnote` forms retain their respective rectangular and hexagonal outlines.

### Requirement: Render verified structural note callout pointers

The structural presenter SHALL retain the attachment of each supported note and render the verified filled pointer style where applicable.

#### Scenario: Attached callout with authored fill

- **WHEN** a structural note uses the verified PlantUML callout form and has an authored fill
- **THEN** SVG and PNG show a tapered pointer in the same effective fill as the note body, aimed at the measured target, while the note stays on its authored side.

#### Scenario: Relationship and multi-target notes

- **WHEN** a relationship note or a named note linked to multiple targets is rendered
- **THEN** the note retains its measured relationship or node attachments and uses independent leaders where routed.

#### Scenario: Quoted Class member notes in a dense stack

- **WHEN** accepted multiline Class notes name styled or multiword member rows
- **THEN** each folded pointer reaches the visible measured row from its authored side, with room for the note bodies beside the owning card.

#### Scenario: Component notes on leaves and containers

- **WHEN** a Component diagram attaches a direct note to a leaf component or empty package, and attaches a separate note to a populated container
- **THEN** each note preserves its authored side, the direct callout shares its effective fill with its pointer, and the container note uses an independent dashed leader.

### Requirement: Preserve Component package and folder glyphs

The Component presenter SHALL distinguish the verified package and folder glyphs while retaining semantic containment and link endpoints.

#### Scenario: Default and explicit package enclosures

- **WHEN** a Component diagram mixes default packages, supported explicit package styles, empty packages, and authored folders
- **THEN** the loaded package style controls the populated package enclosure, empty aliased packages retain distinct tab and description labels, and authored folders retain a measured tab, their stereotype and their fill.

#### Scenario: Nested packages with relations and notes

- **WHEN** package enclosures participate in a nested or rotated Component graph
- **THEN** the layout preserves child membership and attachment to the painted outline, including when it adds constraints to pack disconnected siblings.
