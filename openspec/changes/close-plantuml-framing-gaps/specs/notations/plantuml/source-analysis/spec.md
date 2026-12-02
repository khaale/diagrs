## ADDED Requirements

### Requirement: Compatible PlantUML block closing and Jaws notes

The frontend SHALL accept the pinned and verified closing forms for UML blocks and the verified multiline Jaws note forms. It SHALL retain authored source ranges and prevent literal note text from executing as a directive.

#### Scenario: An alternate closer precedes a valid sibling

- **WHEN** a UML block uses a verified alternate close and is followed by a valid sibling
- **THEN** the frontend identifies both blocks and keeps them separately inspectable and renderable

#### Scenario: A Sequence note contains a Jaws multiline block

- **WHEN** an accepted Sequence note uses the verified `!!!` form
- **THEN** inspection and rendering preserve both text lines and their authored origins

#### Scenario: Malformed framing or a literal data marker

- **WHEN** a closing marker or multiline form is malformed or appears inside an authored literal
- **THEN** the frontend preserves literal data and reports applicable diagnostics locally while retaining valid sibling blocks
