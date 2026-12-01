# PlantUML support

The comparison target is Java PlantUML **1.2026.2** (`bb8550d`). The
[baseline](../../tests/plantuml-baseline/README.md) records the artifact digest,
commands, Java verdicts and reviewed expectations. The statuses below describe
**M2 (`analyze-plantuml-components`)**. Run the
[consumer checks](../../tests/pipeline-consumer/README.md#plantuml-component-analysis-m2)
for the diagrs assertions and the independent Java verdicts.

| Construct or case | Syntax | Analysis | Layout | SVG | PNG | Evidence and next milestone |
|---|---|---|---|---|---|---|
| Components, aliases, stereotypes, nested packages and a cross-package dependency | Supported | Supported | Unsupported | Unsupported | Unsupported | [Nested packages](../../tests/plantuml-baseline/cases/nested-packages/input.puml) and [identity and source order](../../tests/pipeline-consumer/fixtures/m2/identity.puml). M3 covers rendering. |
| Relative `!include` and local procedures with positional literal arguments | Supported | Supported | Unsupported | Unsupported | Unsupported | [Two generated commands](../../tests/pipeline-consumer/fixtures/m2/expansion.puml) with byte ranges, invocation and definition spans, and the include chain. |
| TIM expressions in procedure calls and command text | Partial | Partial | Unsupported | Unsupported | Unsupported | [Expressions](../../tests/pipeline-consumer/fixtures/m2/expressions.puml). The AST retains unsupported expressions and analysis recovers the surrounding components. |
| Hidden directional edge | Supported | Supported | Unsupported | Unsupported | Unsupported | [Hidden edge](../../tests/plantuml-baseline/cases/hidden-edge/input.puml). The AST and model retain visibility and direction. M3 covers placement and the omitted stroke. |
| Typed ports, implicit endpoints and edges crossing container boundaries | Supported | Supported | Unsupported | Unsupported | Unsupported | [Ports and aliases](../../tests/pipeline-consumer/fixtures/m2/ports.puml). Queries expose port owners and keep a single identity for repeated endpoints. |
| Component style properties | Supported | Partial | Unsupported | Unsupported | Unsupported | [Hidden-edge style fixture](../../tests/plantuml-baseline/cases/hidden-edge/input.puml). Analysis exposes source-linked properties. M3 covers style precedence, label measurement and painting. |
| Invalid component declaration and unrecognized command | Supported | Supported | N/A | N/A | N/A | [Invalid declaration](../../tests/pipeline-consumer/fixtures/m2/invalid.puml) and [unrecognized command](../../tests/pipeline-consumer/fixtures/m2/unknown.puml). Strict validation reports distinct diagnostics and recovery retains the surrounding declarations as a partial inventory. |
| Recognized note command outside the component subset | Partial | Partial | Unsupported | Unsupported | Unsupported | [Note fixture](../../tests/pipeline-consumer/fixtures/m2/unsupported.puml). Java accepts the note. diagrs retains a recovery node with a located coverage diagnostic and the surrounding components. |
| Multiple component blocks with different completeness | Supported | Supported | Unsupported | Unsupported | Unsupported | [Consumer tests](../../tests/pipeline-consumer/tests/plantuml.rs) exercise independent block diagnostics and mixed family registration. M4 targets structural and sequence queries in one PlantUML file. |
| Sequence participants, messages, `alt/else` and activations | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [Branch fixture](../../tests/plantuml-baseline/cases/sequence-branches/expected.json). M4. |
| Sequence external endpoints and Teoz parallel messages | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [M4 acceptance tasks](../../openspec/changes/support-plantuml-sequences/tasks.md). |
| Invalid sequence command and sequence-specific syntax diagnosis | Unsupported | Unsupported | N/A | N/A | N/A | [Negative fixture](../../tests/plantuml-baseline/cases/invalid-sequence/expected.json). Java rejects this case. M4 adds sequence analysis. |
| Standard C4 include with `Person`, `Container` and `Rel` | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | [M5 C4 scope](../../openspec/changes/expand-plantuml-conformance/specs/notations/plantuml/c4-container-input/spec.md) targets catalog facts and authored call sites. |
| Other families, including class, activity, state and timing | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | M2 covers the component subset of structural diagrams. |

The M1 hidden-edge comparator uses a hand-authored observation to exercise
detection of a missing ordering hint. Layout and export evidence for PlantUML
will come from the M3 pipeline.
[Comparator commands](../../tests/plantuml-baseline/README.md#exercise-the-semantic-comparator) ·
[Matrix legend](README.md#reading-the-stages)
