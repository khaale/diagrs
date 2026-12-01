## Why

The local audit uncovered valid diagrams rejected by one candidate and successful parses that lost meaning. The project needs repeatable evidence for frontend choices.

## What Changes

- Pin a Java oracle and its invocation.
- Pair original input files with reviewed expectations.
- Record a parser reuse decision.

## Capabilities

### New Capabilities

- `notations/plantuml/compatibility-fixtures` — Define reproducible compatibility cases for checking dialect acceptance and expected semantic facts.

### Modified Capabilities

## Impact

First roadmap milestone. Supplies fixtures and a test-only Java oracle to all subsequent PlantUML changes.
