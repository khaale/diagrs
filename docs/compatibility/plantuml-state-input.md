# PlantUML State descriptions, direction and visibility

Verified in `expand-plantuml-state-input` against Java PlantUML 1.2026.2
(`bb8550d`). The [original fixtures and expectations](../../tests/plantuml-baseline/cases/state-residual/expected.json)
include a control for each new behavior and malformed commands beside valid blocks.

| Construct | Verified behavior |
|---|---|
| `S : intake: check seal` followed by more `S : …` commands | The first colon separates the owner from the description. Subsequent colons remain in the row. Rows render in source order below the state label. The alias resolves within its composite scope, including before a declaration. A description can introduce an implicit state used by a later transition. State IDs such as `title` and `note` can own rows, and shared directives with distinct syntax still apply. Each row has its own authored origin in typed analysis and portable inspection v2. |
| `Source -L-> Target` and `Target <L- Source` | Both retain the semantic transition from Source to Target. The authored direction appears in typed analysis and portable inspection v2. The existing State ELK path receives a placement preference. The target appears to the left in both isolated examples, while `Source --> Target` places it below. With `left to right direction`, the isolated `-L->` places its target above the source. Event, guard and action facts retain their existing fields. |
| Default empty description, `hide empty description` and `show empty description` | Implicit and explicit simple states show the lower compartment and divider by default, including children of composites. The last command applies within the State block. Hide gives empty simple states a compact title-only body. Show restores the default. Populated simple descriptions and composite header separators remain visible under either setting. A malformed selector produces a located diagnostic and a following Sequence block remains independently inspectable and renderable. |

The layout evaluation for State and the current defaults are documented in
[PlantUML State layout](plantuml-state-graphviz.md). Direction is a preference when a graph
has competing constraints. The verified description owner is a same-scope
state name or alias. Cross-scope and qualified description owners and
additional State glyphs remain outside this change.

The [synthetic compartment fixture](../../tests/pipeline-consumer/fixtures/classic-layout/state-compartments.puml)
and [pinned Java SVG check](../../tests/plantuml-baseline/state-residual.py)
exercise default, show and hide in classic and authored ELK independently.
The Java probe keeps simple description rows under both engines. Java classic
also draws the populated composite description in its header. Java ELK omits
that composite text. Diagrs continues to display authored composite
descriptions in both engines. In the ELK probe, the composite description
extends beyond the outline in both the starting and updated renderers. The
[measured layout regression](../../tests/pipeline-consumer/tests/plantuml_classic_layout.rs)
checks that the empty band increases the measured node height and places the
divider inside the resulting outline under both diagrs engine selections.

The compartment replay preserves all prior successful renders in the default,
portal and C4 profiles. Four State SVGs change. The full batch and all ten
chunks match singleton SVG order and aggregate exit status in each profile.

### Earlier State input replay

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
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer \
  --features classic-layout --test plantuml_classic_layout state_description_compartments
CARGO_INCREMENTAL=0 cargo build --locked -p diagrs-cli --bin diagrs
target/debug/diagrs render --notation plantuml --format svg --block 8 \
  tests/plantuml-baseline/cases/state-residual/input.puml -o sequence-sibling.svg
```

[Digest-pinned verdict check](../../tests/plantuml-baseline/README.md) ·
[Java visual checks](../../tests/plantuml-baseline/state-residual.py) ·
[Typed model and inspection checks](../../tests/pipeline-consumer/tests/behavioral.rs) ·
[State scene checks](../../tests/pipeline-consumer/tests/uml_render.rs)
