# PlantUML State descriptions, direction and visibility

Verified in `expand-plantuml-state-input` against Java PlantUML 1.2026.2
(`bb8550d`). The [original fixtures and expectations](../../tests/plantuml-baseline/cases/state-residual/expected.json)
include a control for each new behavior and malformed commands beside valid blocks.

| Construct | Verified behavior |
|---|---|
| `S : intake: check seal` followed by more `S : …` commands | The first colon separates the owner from the description. Subsequent colons remain in the row. Rows render in source order below the state label. The alias resolves within its composite scope, including before a declaration. A description can introduce an implicit state used by a later transition. State IDs such as `title` and `note` can own rows, and shared directives with distinct syntax still apply. Each row has its own authored origin in typed analysis and portable inspection v2. |
| `Source -L-> Target` and `Target <L- Source` | Both retain the semantic transition from Source to Target. The authored direction appears in typed analysis and portable inspection v2. The existing State ELK path receives a placement preference. The target appears to the left in both isolated examples, while `Source --> Target` places it below. With `left to right direction`, the isolated `-L->` places its target above the source. Event, guard and action facts retain their existing fields. |
| `hide empty description` and `show empty description` | The last command applies within the State block. Hide keeps the empty state and its transitions visible with a compact title-only body. Show restores its empty compartment and divider. Populated descriptions remain visible under either setting. A malformed selector produces a located diagnostic and a following Sequence block remains independently inspectable and renderable. |

The layout evaluation for State and the current defaults are documented in
[PlantUML State layout](plantuml-state-graphviz.md). Direction is a preference when a graph
has competing constraints. The verified description owner is a same-scope
state name or alias. Cross-scope and qualified description owners and
additional State glyphs remain outside this change. Diagrs keeps its existing
compact treatment of empty states in diagrams without a visibility command.

| Private replay profile | Baseline | Updated | Lost prior successes |
|---|---:|---:|---:|
| Default | 278/305 | 282/305 | 0 |
| Macros and procedures plus bundled libraries | 288/305 | 292/305 | 0 |

All four targeted inputs now render in both profiles. Previously successful
SVGs are byte-identical. In each profile, a single batch of all 305 inputs and
each of ten smaller batches match the ordered singleton SVGs and aggregate
exit status. Mindmap and unrelated failures remain deferred.

```sh
python3 -B tests/plantuml-baseline/state-residual.py \
  --jar /path/to/plantuml-1.2026.2.jar
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer \
  --features uml-render --test behavioral --test uml_render state_
CARGO_INCREMENTAL=0 cargo build --locked -p diagrs-cli --bin diagrs
target/debug/diagrs render --notation plantuml --format svg --block 8 \
  tests/plantuml-baseline/cases/state-residual/input.puml -o sequence-sibling.svg
```

[Digest-pinned verdict check](../../tests/plantuml-baseline/README.md) ·
[Java visual checks](../../tests/plantuml-baseline/state-residual.py) ·
[Typed model and inspection checks](../../tests/pipeline-consumer/tests/behavioral.rs) ·
[State scene checks](../../tests/pipeline-consumer/tests/uml_render.rs)
