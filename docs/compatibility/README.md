# Dialect support

Use the matrix for the notation your document is written in. Each row describes a construct or a bounded family of diagrams. Read across to see how far an unchanged input can go through the public diagrs API. The roadmap column identifies planned work separately from the verified behavior.

| Input notation | Upstream comparison target | Detailed matrix |
|---|---|---|
| PlantUML | Java PlantUML 1.2026.2, build `bb8550d` | [PlantUML constructs, gaps and evidence](plantuml.md) |
| Mermaid | Version selection pending for the optional sequence frontend | [Mermaid constructs, gaps and evidence](mermaid.md) |

## Reading the stages

| Stage | What a passing case demonstrates |
|---|---|
| Syntax | The diagrs frontend accepts the unchanged source and exposes the relevant syntax, or reports the expected diagnostic for an invalid case. |
| Analysis | Queries return the expected identities, relationships and source locations. For recovery cases, diagnostics and completeness are also observable. |
| Layout | The selected engine preserves the tested ordering, containment or routing constraints. |
| SVG / PNG | The actual exporter produces the expected visible content and omissions for that input in the named format. |

| Status | Meaning |
|---|---|
| Supported | A reproducible diagrs test passes for the stated scope and stage. |
| Partial | A test demonstrates a working subset and a specific limitation. The row names both. |
| Unsupported | The required frontend or stage is absent in the recorded revision, or a test demonstrates the missing behavior. |
| Unverified | Evidence for this stage or construct is insufficient. Unlisted constructs also have this status. |
| N/A | This stage has no meaningful result for the case, for example rendering an invalid input. |

## Maintaining a matrix

When a change affects dialect behavior, update the affected rows in the same commit. Record the upstream target and the tested diagrs revision or change ID. Link the smallest reproducible input and the check that exercises the claimed stage. Split a row when two constructs or output formats have different results. A regression should name the failing case and narrow the claim. An upstream acceptance result, candidate-parser experiment or test-only notation supplies comparison evidence only.

For a new notation, add a page to this directory and an entry above. Use the same stages and statuses, with rows named in that notation's own syntax. Shared family models and renderers still need an end-to-end case from each claimed input notation. Release reports can link to the matrix at their release tag and to the underlying per-block results.
