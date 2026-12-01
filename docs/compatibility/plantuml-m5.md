# PlantUML conformance in M5

M5 targets Java PlantUML **1.2026.2** (`bb8550d`). The SHA-256-pinned Java
syntax oracle validates unchanged source, and the analysis-only Rust consumer
compares reviewed per-block facts. The stages and release scope are described
in the [support matrix](plantuml.md) and [oracle instructions](../../tests/plantuml-baseline/README.md).

## Observed block results

The Activity rows below record M5. M8 now analyzes the control flow in both
examples. Effective action fills and rendering remain outside the verified
scope. [Behavioral UML scope](plantuml.md#behavioral-uml-scope)

| Executable example | Java outcome | diagrs analysis and claim |
|---|---|---|
| [C4 container](examples/c4-container.md), block 1 | Accepted, description | Complete. Includes the C4 library, declares two rectangles with their aliases, titles and stereotypes, and resolves a labeled relation with the authored locations. The reviewed facts match. |
| [Local same-name procedure](examples/local-person.md), block 1 | Accepted, description | Complete. A local `Person` definition yields a `service` rectangle. The reviewed facts and call span match, and the role query for `person` is empty. |
| [Three sequence blocks](examples/multi-block.md), blocks 1, 2 and 3 | All accepted, sequence | All complete. The independently scoped participants, message endpoints, labels and block order match. |
| [Project architecture](examples/project-puml-architecture.md), block 1 | Accepted, description | Partial. All reviewed component names, package memberships and selected edges match. The scope covers those inventory facts. The `skinparam packageStyle frame` directive produces a coverage diagnostic and is excluded. |
| [Project pipeline](examples/project-puml-pipeline.md), block 1 | Accepted, sequence | Partial. The model has seven participants and three `alt` fragments. The reviewed comparison fails because the `opt` branch and its warning message are absent. A note also produces a coverage diagnostic. There is no passing claim for this input. |
| [Styled activity](examples/activity-style.md), block 1 | Accepted, activity | Partial. The AST retains the reviewed selectors and values. The activity model and effective action fills are absent. There is no passing claim for this input. |
| [Mixed sequence and activity](examples/mixed-sequence-activity.md), blocks 1 and 2 | Block 1 accepted, sequence. Block 2 accepted, activity. | Partially covered document. Block 1 is complete and its reviewed message matches. Block 2 has no activity model and fails its reviewed action assertion. The scoped claim covers block 1. |
| [Incomplete pragma](examples/invalid-pragma.md), block 1 | Rejected, exit 200, Java line 1 | Invalid source per Java. diagrs returns a partial block with a located unsupported-command diagnostic at `!pragma`. |

The Git blob IDs and source revisions for the imported project files are listed
with the [corpus provenance](../../tests/plantuml-baseline/README.md#expanded-corpus).
The [consumer regressions](../../tests/pipeline-consumer/tests/conformance_m5.rs)
also check the transitive definition and include origins, local definitions,
denied permissions and mixed-block recovery.

## The C4 change measured against M4a

The same [input bytes](../../tests/plantuml-baseline/cases/c4-container/input.puml)
and [reviewed assertions](../../tests/plantuml-baseline/cases/c4-container/expected.json)
were used before and after the runtime change.

| Assertion | M4a `9a7d98d` | M5 |
|---|---|---|
| Root bundled include at bytes `10..36` | Unsupported resource class | Resolved with the bundled-library grant |
| `U`, title `User`, stereotype `person`, call `37..54` | Absent | One rectangle |
| `Api`, title `API`, stereotype `container`, call `55..84` | Absent | One rectangle |
| `U` → `Api`, label `calls`, call `85..105` | Absent | One resolved relation |
| Structural query and strict validation | No model, five diagnostics | Complete structural model, zero diagnostics |

[Baseline observation](../../tests/plantuml-baseline/evidence/m5-c4-before.txt) ·
[M5 observation](../../tests/plantuml-baseline/evidence/m5-c4-after.json)

M5 bundles the selected original definitions from Java PlantUML's
C4-PlantUML 2.13.0 resources. The application supplies a resolver and grants
`bundled_libraries`, `macros_and_procedures`, `functions_and_expressions`,
`conditionals` and `loops`. The transitive includes, procedures,
functions and control flow use the frontend's ordinary expansion paths.
The structural parser reads the emitted rectangles, stereotypes and arrow.
The supported scope covers the exercised literal calls. Library styling,
legend initialization and the wider TIM program remain outside M5.
[Embedded definitions and upstream line ranges](../../crates/notations/plantuml/stdlib/c4/README.md)

With the resource and evaluation grants in place and the procedure grant
disabled, analysis reports `PolicyDenied` at each authored call. Disabling
functions and expressions, conditionals, or loops independently yields a
located denial in the corresponding upstream definition. Default permissions
deny the include before any resolver request. Nested destinations remain
under the caller's resolver policy.

The [default-off include](examples/c4-include-denied.md) and
[denied procedure calls](examples/c4-macros-denied.md) have their own examples.

## Negative control

The [observer](../../tests/pipeline-consumer/examples/m5_observe.rs) can
supply a copy of the bundled library with just the call to the relationship helper removed from
the `Rel` procedure. The original C4 input and Java oracle remain identical. That
analysis reports a complete model with both rectangles and zero relations.
The comparator exits 1 and reports the missing `U -> Api` edge. The control
therefore provides no passing C4 relationship or whole-case claim. The
positive claim above is specific to the intact definitions.
[Control observation](../../tests/plantuml-baseline/evidence/m5-c4-negative.json)

## Reproduce

Use the `baseline` shell function from the
[oracle instructions](../../tests/plantuml-baseline/README.md#run-from-a-clean-checkout).

```sh
cargo test -p pipeline-consumer
cargo build -p pipeline-consumer --example m5_observe
observe=target/debug/examples/m5_observe

for case in c4-container local-person multi-block project-puml-architecture mixed-sequence-activity; do
  "$observe" "$case" >"$baseline_tmp/$case.json"
  baseline compare "$case" "$baseline_tmp/$case.json" || break
done

# These Java-valid inputs have documented semantic gaps (comparison exits 1).
for case in activity-style project-puml-pipeline; do
  "$observe" "$case" >"$baseline_tmp/$case.json"
  baseline compare "$case" "$baseline_tmp/$case.json"
done

"$observe" c4-container --deny-macros
"$observe" c4-container --drop-relation >"$baseline_tmp/negative.json"
baseline compare c4-container "$baseline_tmp/negative.json"
# Java accepts block 1. Comparison exits 1 and reports the missing U -> Api edge.
```
