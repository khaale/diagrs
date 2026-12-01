## Why

An architecture repository needs a reliable inventory from unchanged PlantUML documents, with source locations for missing catalog entries.

## What Changes

- Expose preprocessing and a source-linked PlantUML AST.
- Expose a structural model for a selected block.
- Distinguish partial analysis from full success.

## Capabilities

### New Capabilities

- `notations/plantuml/source-analysis` — Expose typed PlantUML syntax and navigable source origins to analysis clients.
- `core/model/structural` — Provide queryable identities, containment and resolved relationships for structural diagrams.

### Modified Capabilities

## Impact

Depends on establish-plantuml-baseline. Introduces the first public Rust analysis interfaces and enables independent layout work.
