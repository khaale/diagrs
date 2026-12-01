## ADDED Requirements

### Requirement: Pinned themes and standard library

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Bundled libraries

- **WHEN** a clean offline consumer requests pinned resources including C4 boundaries, external elements, database, queue, tags, relationships and legends
- **THEN** the packaged resources resolve with the proper grants across native and WASM, diagrams preserve reviewed roles and relationships and paired exports show their library-defined appearance.

#### Scenario: Theme customization

- **WHEN** a document loads a pinned theme, overrides a variable or a property and restores a local style
- **THEN** Java and diagrs agree on the measured property effects and precedence; theme and nested resource lookups use the independent request grants.
