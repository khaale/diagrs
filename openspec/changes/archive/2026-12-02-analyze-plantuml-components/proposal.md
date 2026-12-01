## Why

An architecture repository needs a reliable inventory from unchanged PlantUML documents, with source locations for missing catalog entries.

## What Changes

- Expose preprocessing and a source-linked PlantUML AST.
- Expose a structural model for a selected block.
- Distinguish partial analysis from full success.

## Capabilities

### New Capabilities

- `core/analysis/family-composition` — Register linked notation frontends and semantic families and query typed block results in an analysis-only application.

- `notations/plantuml/source-analysis` — Expose typed PlantUML syntax and navigable source origins to analysis clients.
- `core/model/structural` — Provide queryable identities, containment and resolved relationships for structural diagrams.

### Modified Capabilities

## Impact

Depends on `establish-plantuml-baseline` and `exercise-pipeline-contracts`. Adds PlantUML and structural analysis to the public pipeline and enables independent layout work.
