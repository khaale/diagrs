# PlantUML support

Comparison target: Java PlantUML **1.2026.2** (`bb8550d`). The [baseline](../../tests/plantuml-baseline/README.md) records the artifact digest, commands, Java verdicts and reviewed expectations. The statuses below describe diagrs through **M1a (`7972607`)**. That revision exposes an executable pipeline for a consumer-defined test language. Its production PlantUML frontend is scheduled for M2.

| Construct or case | Syntax | Analysis | Layout | SVG | PNG | Evidence and next milestone |
|---|---|---|---|---|---|---|
| Components, aliases, stereotypes, nested packages and a cross-package dependency | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [Nested packages](../../tests/plantuml-baseline/cases/nested-packages/expected.json). M2 analysis, M3 rendering. |
| Relative `!include` and a procedure-generated component with invocation and definition spans | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [Local include](../../tests/plantuml-baseline/cases/local-include/expected.json). M2 expansion and source navigation. |
| Hidden directional edge, ordering hint and omitted stroke | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [Hidden edge](../../tests/plantuml-baseline/cases/hidden-edge/expected.json). M2 modifier and endpoint analysis, M3 placement and painting. |
| Typed ports and edges crossing container boundaries | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [M2 analysis tasks](../../openspec/changes/analyze-plantuml-components/tasks.md) and [M3 rendering tasks](../../openspec/changes/render-component-diagrams/tasks.md). |
| Component styles and measured labels | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | M3 covers style precedence, Cyrillic labels and consistent line breaks in both exports. |
| Sequence participants, messages, `alt/else` and activations | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [Branch fixture](../../tests/plantuml-baseline/cases/sequence-branches/expected.json). M4. |
| Sequence external endpoints and Teoz parallel messages | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [M4 acceptance tasks](../../openspec/changes/support-plantuml-sequences/tasks.md). |
| Invalid sequence command and per-block diagnostics | Unsupported | Unsupported | N/A | N/A | N/A | [Negative fixture](../../tests/plantuml-baseline/cases/invalid-sequence/expected.json). Java rejects this case. M2 targets strict and recovering diagnostics. |
| Multiple diagram blocks with mixed families | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | M4 targets structural and sequence queries in one file. M5 adds per-block coverage reporting. |
| Standard C4 include with `Person`, `Container` and `Rel` | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [M5 C4 scope](../../openspec/changes/expand-plantuml-conformance/specs/notations/plantuml/c4-container-input/spec.md) targets catalog facts and authored call sites. |
| Other families, including class, activity, state and timing | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | No production frontend for these families in the recorded revision. |

The hidden-edge comparator in M1 runs on a hand-authored observation. It establishes that the harness catches a missing ordering hint. M3 will need an observation from the actual layout and exporter to establish rendering support. [Comparator commands](../../tests/plantuml-baseline/README.md#exercise-the-semantic-comparator) · [Matrix legend](README.md#reading-the-stages)
