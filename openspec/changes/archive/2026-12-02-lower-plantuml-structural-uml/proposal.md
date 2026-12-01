## Why

PlantUML users need their unchanged Class, Object, Use Case and Deployment inputs to populate the same structural domain model used by other frontends.

## What Changes

Map notation-specific declarations, members, containment and relations from the source-linked PlantUML AST into the public structural family. Register syntax inspection for the frontend. Semantic inspection is provided by the family.

The component-context follow-up preserves the pinned PlantUML description
declaration inventory in the existing component family and its SVG and PNG
presenter, including syntax shared with other PlantUML families.

## Capabilities

- `notations/plantuml/structural-uml-input` — Parse the four PlantUML diagram types and lower them with authored origins and per-block recovery.

## Impact

Depends on the [structural family model](../2026-12-02-model-structural-uml/proposal.md), [extensible inspection](../2026-12-02-generalize-diagram-inspection/proposal.md) and the existing M5 conformance harness. Java acceptance and the support matrix remain specific to PlantUML.
