## ADDED Requirements

### Requirement: Residual Sequence statement and label boundaries

The PlantUML frontend SHALL preserve the verified statement boundaries and multiline labels in Sequence input. It SHALL retain authored text, origins and event order.

#### Scenario: An accepted form spans physical lines

- **WHEN** a Sequence source contains a verified multiline statement or label beside ordinary messages
- **THEN** analysis associates the text with its intended event or annotation, and rendering retains its visible content and order

#### Scenario: A malformed form is followed by a valid sibling block

- **WHEN** the verified grammar rejects a malformed Sequence form
- **THEN** the diagnostic identifies the authored range and the valid sibling remains inspectable and renderable
