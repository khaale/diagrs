## ADDED Requirements

### Requirement: PlantUML structural layout selection

For eligible structural PlantUML blocks, hosts whose conventional backend meets the documented compatibility and packaging criteria SHALL use it as the host default. Engine selection SHALL honor the existing precedence and unavailable engine diagnostics.

#### Scenario: Authored ELK request

- **WHEN** a compatible host renders two structural blocks with no caller override, one without an engine request and one with `!pragma layout elk`
- **THEN** the ordinary block uses the documented host default and the explicitly annotated block uses ELK when available
