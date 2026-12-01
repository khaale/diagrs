# notations/plantuml/class-packages Specification

## Purpose
Preserve PlantUML class package containment and authored locations.

## Requirements

### Requirement: Preserve class package containment

The PlantUML frontend SHALL lower named brace-delimited class packages, including nested packages, into source-linked containment accessible to typed queries and inspection v2.

#### Scenario: Relation across a package boundary

- **WHEN** an input declares a classifier in a nested package and connects it to a uniquely named classifier outside the package
- **THEN** analysis retains both parent-child relationships, the two distinct classifier identities, the resolved relationship and their authored origins, and rendering displays the nested frames and the connection.
