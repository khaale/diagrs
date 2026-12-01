## Context

Limit the initial paired examples to declared participants, directed messages and alternative branches. Extend the supported subset through explicit fixture coverage.

## Decisions

**Parse a narrow Mermaid sequence subset with its own AST.** Retain Mermaid tokens, source ranges and diagnostics for the supported inputs.

**Reuse sequence semantics, placement and export.** Lower into the shared sequence model. Compare a paired PlantUML input by semantic facts and verify source navigation separately for each notation.

## Risks and trade-offs

Arrows can carry different meanings in different dialects. Define equivalence per fixture for the facts being checked and mark unhandled constructs as partial.
