## ADDED Requirements

### Requirement: PlantUML structural layout selection

For eligible simple structural PlantUML blocks, hosts that ship the verified Rust Graphviz backend SHALL use it as the automatic choice. Other automatic cases SHALL use ELK, including cases with invalid or incomplete candidate geometry. Engine selection SHALL honor the existing precedence and report explicit engine failures.

#### Scenario: Authored ELK request

- **WHEN** a compatible host renders two structural blocks with no caller override, one without an engine request and one with `!pragma layout elk`
- **THEN** the ordinary block uses the documented host default and the explicitly annotated block uses ELK when available

#### Scenario: An automatic graph falls outside the Rust Graphviz profile

- **WHEN** a structural PlantUML block is too large, requires unsupported placement constraints or fails the automatic Rust Graphviz placement checks
- **THEN** it uses ELK according to the host's automatic policy
