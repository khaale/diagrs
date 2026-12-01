# notations/plantuml/coverage-reporting Specification

## Purpose
Explain the tested scope and known gaps of dialect support for each release.

## Requirements

### Requirement: Scoped compatibility claims

A release compatibility report SHALL identify the target Java version, tested families and constructs, evidence from unchanged documents, and known gaps. A claim SHALL require passing acceptance and semantic checks for its declared scope.

#### Scenario: Partial semantic coverage

- **WHEN** a Java-valid C4 fixture parses but loses a declared relationship
- **THEN** the report identifies the missing behavior and excludes it from the passing scope.

### Requirement: Per-block evidence

The report SHALL distinguish invalid source, unsupported valid constructs and successful semantic checks for each tested block.

#### Scenario: Multi-diagram document

- **WHEN** one block is covered and another contains a valid unsupported construct
- **THEN** the results identify the respective blocks and the document is reported as partially covered.
