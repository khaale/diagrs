# Dialect support

Use these matrices to check which input diagrams diagrs can parse and query. The PlantUML index follows upstream diagram types and lists shared language features separately. Rendering and file output belong to the [shared pipeline](../module-architecture.md#extension-points).

| Input notation | Upstream comparison target | Detailed matrix |
|---|---|---|
| PlantUML | Java PlantUML 1.2026.2, build `bb8550d` | [Diagram types](plantuml.md) · [Shared language features](plantuml.md#shared-plantuml-language-features) · [M5 conformance report](plantuml-m5.md) · [Library preprocessing](plantuml-library-preprocessing.md) · [Local include selection](plantuml-include-selection.md) · [URL resources](plantuml-url-resources.md) · [Style cascade](plantuml-style-cascade.md) · [Visibility and grouping](plantuml-visibility-and-groups.md) · [Creole inventory](plantuml-creole.md) · [Class and ER inventory](plantuml-class-er.md) · [Structural input follow-up](plantuml-structural-input.md) · [Residual Class and Object syntax](plantuml-class-object-syntax.md) · [Class dispatch and mixed shapes](plantuml-class-dispatch.md) · [Package headers and structural notes](plantuml-structural-annotations.md) · [Structural layout engines](plantuml-classic-layout.md) · [State layout](plantuml-state-graphviz.md) · [Command-line compatibility](plantuml-cli.md) |
| Mermaid | Mermaid CLI 11.12.0 with Mermaid 11.12.0 for the listed CLI fixtures | [Mermaid constructs, gaps and evidence](mermaid.md) · [Command-line compatibility](mermaid-cli.md) |
| BPMN | OMG BPMN 2.0.2 XML and Kroki’s bpmn-js reference viewer | [Process and BPMN DI coverage](bpmn.md) |

[Browse the compatibility examples](examples/README.md) for the original inputs,
paired PlantUML and bpmn-js references, diagrs SVG and PNG exports, diagnostics
and verified public API observations.

The [explicit PlantUML Component ELK profile](plantuml-classic-layout.md#explicit-plantuml-component-elk)
records the qualified compound scope and comparisons with pinned Java.
The [experimental TALA comparison](structural-tala-evaluation.md) records
matched Component measurements, fixed ELK bounds, and native and WASM evidence.

The [native TALA profile](plantuml-tala.md) covers opt-in engine selection,
package-local placement hints and Java PlantUML compatibility.

## Portable PlantUML inspection

The component, sequence, structural UML and behavioral UML subsets expose AST
and model inspection through their registered frontend and family projectors. Both wire versions are exercised
by the [native CLI acceptance suite](../../tests/portable-inspection/verify_native.py)
and the [browser consumer](../../tests/browser-consumer/). V2 records per-block
projection availability alongside the authored byte range and diagnostics.
Class inspection v2 includes package ancestry and classifier membership.
The six UML rendering additions and their executable comparisons are linked
from the [PlantUML support matrix](plantuml.md#uml-diagrams).

## Reading the stages

| Stage | What a passing case demonstrates |
|---|---|
| Syntax | The diagrs frontend accepts the unchanged source and exposes the relevant syntax, or reports the expected diagnostic for an invalid case. |
| Analysis | Queries return the expected identities, relationships and source locations. For recovery cases, diagnostics and completeness are also observable. |

| Status | Meaning |
|---|---|
| Supported | A reproducible diagrs test passes for the stated scope and stage. |
| Partial | A test demonstrates a working subset and a specific limitation. The row names both. |
| Planned | Support is intended for the stated scope. Verified behavior is reported as Partial or Supported once a reproducible test passes. |
| Unsupported | The required frontend or stage is absent in the recorded revision, or a test demonstrates the missing behavior. |
| Unverified | Evidence for this stage or construct is insufficient. Unlisted constructs also have this status. |
| N/A | This stage has no meaningful result for the case, for example semantic queries when a notation has no model for the case. |

## Maintaining a matrix

When a change affects dialect behavior, update the affected rows in the same commit. Record the upstream target and the tested diagrs revision or change ID. Link the smallest reproducible input and the check that exercises the claimed stage. Keep one row per diagram type in a type index. Record subset details and links below it, and track cross-cutting features in their own table. A regression should name the failing case and narrow the claim. An upstream acceptance result, candidate-parser experiment or test-only notation supplies comparison evidence only.

For executable evidence, link the generated Markdown page from the matrix
row. The [case format and commands](../../tests/compatibility-examples/README.md)
describe how to add examples and check for stale pages and images.

For a new notation, add a page to this directory and an entry above. Use the same stages and statuses, with rows named in that notation's own syntax. Each input notation needs its own tests through the public AST and query APIs. Release reports can link to the matrix at their release tag and to the underlying per-block results.
