## Context

Use two paired examples. A single message creates two implicit participants. A second example declares participants and exercises directed messages inside alternative branches. Extend the supported subset through explicit fixture coverage.

The optional `crates/notations/mermaid/` package depends on the analysis contracts and sequence family. The application registers its frontend alongside or independently of PlantUML. Consumers can inspect the concrete Mermaid AST directly, query the family model through the facade and enable the existing sequence presenter, layout engine and output adapters for drawing.

## Decisions

**Parse a narrow Mermaid sequence subset with its own AST.** Retain Mermaid tokens, source ranges and diagnostics for the supported inputs.

**Reuse sequence semantics, placement and export.** Lower into the shared sequence model. Compare a paired PlantUML input by semantic facts and verify source navigation separately for each notation.

## Risks and trade-offs

Arrows can carry different meanings in different dialects. Define equivalence per fixture for the facts being checked and mark unhandled constructs as partial.
