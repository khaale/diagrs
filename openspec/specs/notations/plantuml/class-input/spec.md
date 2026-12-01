# notations/plantuml/class-input Specification

## Purpose
Expose classifier and member details from supported PlantUML class declarations.

## Requirements

### Requirement: Inspect classifier and member details

The PlantUML frontend SHALL lower supported enum and abstract class declarations, enum literals, visibility markers and operations with ordinary typed parameters into source-linked Class family facts.

#### Scenario: Mixed-file enum

- **WHEN** a caller analyzes the existing M7p mixed fixture
- **THEN** the previously unsupported enum is inspectable by name and kind, surviving unrelated diagnostics retain their locations, and sibling blocks retain their family identities.

#### Scenario: Member inventory

- **WHEN** a Java-accepted fixture declares an enum with two literals and an abstract class with fields and an operation taking two named parameters
- **THEN** typed queries and portable v2 inspection expose ordered literals and parameters, the declared visibility and result type, and spans selecting the authored declarations. An independent graphics-free consumer can read these facts.

#### Scenario: Partial signature

- **WHEN** an unsupported member occurs between two supported declarations
- **THEN** the unsupported source receives a located diagnostic and the later declaration remains inspectable.
