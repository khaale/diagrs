## ADDED Requirements

### Requirement: Document annotations and attached notes

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Attachment and order

- **WHEN** a fixture uses side, over, or relationship notes, including multi-target notes where accepted
- **THEN** each note retains its authored origin and targets; the visual attachment, side and order match the pinned semantics without altering semantic inventory.

#### Scenario: Document bands

- **WHEN** titles, headers, footers, legends and captions combine with alignment, markup and overrides
- **THEN** each applicable family exports the correct text, order, alignment and bounds, including on multiline input.
