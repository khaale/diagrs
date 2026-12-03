# notations/plantuml/files-and-json Specification

## Purpose
Inspect and render supported file trees and JSON values authored in PlantUML blocks.

## Requirements

### Requirement: Inspect and render declared file paths

The PlantUML frontend SHALL recognize `@startfiles` blocks and expose an ordered tree of the declared paths. Paths SHALL be interpreted as diagram content without filesystem access.

#### Scenario: Interleaved directories

- **WHEN** paths under A, B and A occur in that order, including equal leaf names under distinct parents
- **THEN** inspection shows one directory entry per prefix, siblings in first appearance order and distinct source-linked leaves, and the image preserves these distinctions.

### Requirement: Inspect and render basic JSON documents

The PlantUML frontend SHALL recognize `@startjson` object and array roots, nested objects and arrays, strings, numbers, booleans and null. It SHALL preserve authored ordering and UTF-8 source locations.

#### Scenario: Nested values

- **WHEN** a document contains mixed scalar types, empty collections and a nested key with an escaped string value
- **THEN** typed queries and portable v2 inspection distinguish each value, preserve array order and locate key and value independently; the rendered result shows keys, values and nesting.

#### Scenario: Mixed document recovery

- **WHEN** a malformed JSON block is followed by a valid Files or UML block
- **THEN** inspection reports a located diagnostic and the valid sibling remains independently inspectable and renderable.

### Requirement: Deliver both families through public hosts

The facade, native CLI, PlantUML shim and browser package SHALL render both supported block types through the shared SVG and PNG exporters.

#### Scenario: Independent consumer

- **WHEN** the same source is passed to native and packed browser consumers
- **THEN** inspection v2 preserves the same family facts and both produce displayable SVG and decodable PNG with the expected content.

### Requirement: PlantUML-compatible JSON table presentation

The PlantUML JSON renderer SHALL present objects as ordered key and value rows and arrays as ordered value rows. Nested collections SHALL be linked from their parent row to their own table. Display text SHALL follow the pinned renderer for decoded strings, typed scalar markers and empty collections. Numeric display SHALL preserve the authored numeric token without conversion to floating point.

#### Scenario: Mixed scalars and nested tables

- **WHEN** JSON contains escaped Unicode text, a large integer, booleans, null, the string `"null"`, and nested empty and non-empty collections
- **THEN** SVG and PNG show readable ordered rows and visible links to nested tables, exact numeric text, and distinct boolean, null and string display
- **AND** typed inspection preserves authored values, source spans and collection kinds
