# applications/mermaid-cli Specification

## Purpose
Provide compatible command-line rendering for the supported Mermaid sequence input.

## Requirements

### Requirement: Mermaid CLI compatibility

The `diagrs mmdc` mode and its packaged `mmdc` launcher SHALL reproduce the file-to-SVG workflow for the supported sequence dialect. Its CLI support claim SHALL identify the reference version and passing cases.

#### Scenario: Existing Mermaid invocation

- **WHEN** the same script runs `mmdc -i input.mmd -o output.svg` with the reference and replacement on PATH in turn
- **THEN** both runs succeed on the supported sequence fixture and create an SVG depicting the expected participants and message at the requested path.
