## Context

Use the baseline parser decision and selected component cases. The architecture repository owns catalog access and matching rules.

## Decisions

Extend the M1a core source and block contracts with expansion identities and origins. Keep the concrete AST, preprocessing, include resolution and lowering in `crates/notations/plantuml/`. Put typed containment, relations and queries in `crates/families/structural/`. The existing `crates/diagrs/` facade composes these packages. Register the structural family alongside the M1a consumer's test family and dispatch heterogeneous block results by key. Both the direct API and the facade must work with presentation features disabled. [Package dependencies](../../../../docs/module-architecture.md#active-structure--packages-roles-and-dependencies)

**Expose preprocessing and a source-linked PlantUML AST.** Track half-open UTF-8 byte ranges by file or expansion. Retain the include and invocation chain while lowering typed commands.

**Expose a structural model for a selected block.** Resolve aliases and implicit declarations into model-local identities, preserve containment and typed ports, and attach source origins to elements and relations.

**Distinguish partial analysis from full success.** Keep recovery nodes for unhandled commands and return actionable diagnostics alongside the usable inventory.

Compute completeness per diagram block. Recovery may return recognized declarations alongside diagnostics. Strict validation fails on any syntax error, lost construct or unresolved required meaning. Runtime diagnostics distinguish positively identified syntax errors, recognized unsupported constructs and unrecognized input. The test harness owns the independent Java verdict for a fixture.

## Risks and trade-offs

An adapter can flatten nested group names or drop a hidden arrow before lowering. Use the existing loss cases to exercise both AST and model.
