# Built-in sequence layout

`diagrs-sequence-layout` implements the shared `LayoutEngine` trait with
`MeasuredSequence` and `PlacedSequence` from the sequence family's optional
presentation module. It depends on that family and shared graphics.
The facade feature `sequence-render` provides `sequence_pipeline(font)`
with the built-in engine registered as `sequence`. A caller can register a
compatible engine and select it through `RenderOptions::engine`.

Measured input carries the ordered participant columns, event and branch
occurrences, text metrics, explicit parallel groups and activation endpoints.
The engine uses logical pixels. `LayoutOptions::node_spacing` sets the
preferred participant gap and `rank_spacing` sets the row gap. Header widths,
message labels and self-message loops can widen the participant gaps.
Parallel groups share a row with separate label bands. External arrows use
rails at the two margins. Alternative and optional frames contain their branch events and nested
frames. The project pipeline test checks that the optional frame encloses
the warning and lies between the adjacent parser events. Activation bars follow the start and end event rows, with
open intervals extending to the lifeline bottom and nested levels offset
horizontally. Self-message labels and their backings clear every bar on the
participant that overlaps the full label height. The loop connects to the
active stack on each leg while activation boundaries retain their event rows.
The external sequence fixture verifies the gap at two activation depths in the
shared scene, SVG and PNG.

The M4 layout uses rectilinear routes, boxes for participant headers and
horizontal branch bands. Parallel arrows with overlapping endpoint ranges
can share segments. Compatibility is evaluated on placement invariants.

The [downstream sequence render tests](../../../tests/pipeline-consumer/tests/sequence_render.rs)
check nested branch bounds, shared rows, external routes, activation geometry
and a caller engine's larger spacing. On the unchanged Teoz #656 variant,
both placements retain the same event identities, and the next call
reproduces the default geometry. See the [export evidence](../../diagrs-graphics/README.md#m4-sequence-exports)
for checks on the resulting scenes.

```sh
cargo test --locked -p pipeline-consumer --no-default-features --features sequence-render --test sequence_render
cargo tree --locked -p diagrs-sequence-layout -e normal,build --depth 2
```
