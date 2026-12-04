## Why

The structural TALA evaluation showed that local layout hints can make some diagrams easier to read. On Spring Boot, two package proximity hints reduced crossings from 22 to 17 and turns from 26 to 16 relative to automatic TALA. Authors need a way to try that control in a shared PlantUML file while retaining the original PlantUML rendering and a uniform CLI invocation.

## What Changes

- Offer the full TALA layout engine as an opt-in structural backend in the Rust application and native diagrs CLI.
- Let a PlantUML diagram select its diagrs engine with an ordinary comment. Preserve PlantUML's own layout pragma in the same file.
- Support package-local proximity, direction and fixed-position hints for TALA.
- Add native conformance, cross-engine isolation and Java PlantUML compatibility evidence.

## Capabilities

- `core/layout/engine-selection` adds optional TALA selection and defines precedence for notation-specific overrides.
- `core/layout/structural` defines the TALA geometry and constraint contract.
- `notations/plantuml/layout-directives` defines diagram and package comment directives.

## Scope

Prioritize the verified Component profile, including nested packages, notes and labeled relations. Existing defaults and the ELK and Graphviz adapters remain available. This change covers the full layout adapter and native delivery. Browser delivery and TALA rerouting over frozen ELK placement remain evaluation work.
