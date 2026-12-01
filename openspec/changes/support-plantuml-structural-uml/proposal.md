## Why

Architecture tools need to inspect unchanged PlantUML Class, Object, Use Case and Deployment diagrams.

## What Changes

- Expose public AST and typed queries for typed declarations, identities, containment and relations.
- Add independently reviewed compatibility cases for every named type.

## Capabilities

### New Capabilities

- `notations/plantuml/structural-uml-input` — Analyze Class, Object, Use Case and Deployment source and navigate the resulting facts to their authored locations.

## Impact

Build on M2 identity, origin and diagnostic contracts and the M5 conformance harness. Reuse shared-language support as it lands.
