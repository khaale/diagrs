## ADDED Requirements

### Requirement: Document annotations and attached notes

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Attachment and order

- **WHEN** a fixture uses side, over, or relationship notes, including multi-target notes where accepted
- **THEN** each note retains its authored origin and targets; the visual attachment, side and order match the pinned semantics without altering semantic inventory.

#### Scenario: Document bands

- **WHEN** titles, headers, footers, legends and captions combine with alignment, markup and overrides
- **THEN** each applicable family exports the correct text, order, alignment and bounds, including on multiline input.

### Requirement: Render verified structural note callout pointers

The structural presenter SHALL retain the attachment of each supported note and render the verified filled pointer style where applicable.

#### Scenario: Attached callout with authored fill

- **WHEN** a structural note uses the verified PlantUML callout form and has an authored fill
- **THEN** SVG and PNG show a tapered pointer in the same effective fill as the note body, aimed at the measured target, while the note stays on its authored side.

#### Scenario: Relationship and multi-target notes

- **WHEN** a relationship note or a named note linked to multiple targets is rendered
- **THEN** the note retains its measured relationship or node attachments and uses independent leaders where routed.
