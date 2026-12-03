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
rails at the two margins. After anchoring the routes, the engine fits each
alternative or optional frame to the union of its branch contents. It includes
the interacting lifelines, self-message bends, outside rails reached by messages,
attached note bounds and nested frames. Intervening lifelines fall inside that
span. The operator tab and measured guards can extend the span. PlantUML
paints tabs over activation bars and reserves adjacent clear space for guards.
The header uses available room to the left
when that keeps more unrelated lifelines outside the frame.
Empty nested frames start in their parent’s content lane. Subsequent branches use dashed separators.

Horizontal message legs attach to the facing edge of the deepest activation
present at that row, including a bar starting or ending there. Unactivated
ends attach to the lifeline. Self-messages retain their separate outgoing and
return attachment times and clear the full height of their labels. Normal
labels fit between the participant lines and reserve clearance for activation
bars. In the PlantUML profile, adjacent messages establish local gap constraints
and longer labels can use a whole span across idle lanes. Active intermediate
lanes split it into candidate intervals. They show the diagram underneath by
default, with a backing when an arrow background is specified.

### Participant heads and footboxes

Sequence measurement carries the model's participant kind, label metrics and
the full glyph envelope. The engine uses that envelope for column spacing,
aligns the heads on their lifeline-facing edge and aligns any repeated
footboxes at the end of the interaction. Open activations end above the
footbox row. A taller glyph adds height at the ends of the interaction while
message and branch spacing still use the same compact settings.

The default presenter draws an ordinary card, stick actor, boundary, control,
entity, database cylinder, stacked collections or horizontal queue. Labels sit
inside the cards, stack and queue. For actor, boundary, control, entity and
database, labels sit below the top glyph and above the bottom glyph, next to
the interaction. Styled fills, strokes and linked labels apply to the
corresponding participant. Each bottom glyph uses the same dimensions and
column as its head. PlantUML requests these copies by default.
The [message-only fixture](../../../docs/compatibility/examples/sequence-message.md)
shows the default, and the [Toy theme fixture](../../../docs/compatibility/examples/m6-shared-sequence.md)
shows the explicit hide directive. Mermaid keeps ordinary heads without
PlantUML's footbox default.

The [sequence render tests](../../../tests/pipeline-consumer/tests/sequence_render.rs)
compare the eight declarations in otherwise identical PlantUML sources and
check distinct SVGs and decoded PNGs. The mixed-kind control checks adjacent
envelopes, lifeline alignment, activation attachments, and explicit
`show footbox` / `hide footbox`. The shape audit compares the same sources
with pinned Java PlantUML 1.2026.2 at native size.

PlantUML selects compact spacing at the original SVG scale. Other frontends
start with the standard spacing. The compact defaults use a 24 px minimum
participant card, 7 px horizontal and 6 px vertical card padding, 16 px between
cards and a 7 px row gap. The outer margin is 8 px and the ordinary inset is
6 px. Header and footbox heights include the same measured label and padding.
Non-overlapping parallel labels may share a band. Wrapped text and clearance
from activation bars still increase the required space. Caller-supplied
`node_spacing` and `rank_spacing` replace the default gaps.

### Native-size PlantUML comparison

These intrinsic SVG dimensions use the same authored fixtures and the pinned
Java PlantUML 1.2026.2 comparison. The starting column records integrated
diagrs at `7e8c700`, before repeated cards and compact spacing.

| Fixture | Starting width × height | Compact width × height | Java width × height |
|---|---:|---:|---:|
| Message only | 267.0 × 146.4 | 155.0 × 120.2 | 130 × 121 |
| Alternatives | 300.7 × 368.4 | 187.3 × 256.6 | 177 × 239 |
| External messages | 229.7 × 386.4 | 189.0 × 289.2 | 171 × 293 |
| Project pipeline | 1127.1 × 1860.0 | 1068.3 × 1299.4 | 966 × 1245 |
| Teoz #656 | 504.0 × 188.0 | 205.9 × 148.8 | 184 × 149 |
| Modified Teoz #656 | 504.0 × 258.4 | 205.9 × 180.0 | 191 × 180 |
| Payment alternative | 395.1 × 368.4 | 287.2 × 251.6 | 290 × 226 |
| Toy sequence with hidden footboxes | 326.1 × 269.2 | 214.1 × 195.4 | 205 × 205 |

The [project pipeline](../../../docs/compatibility/examples/project-puml-pipeline.md)
keeps the existing vertical frame positions and heights. At `2260305`, every
frame crossed all seven lifelines and occupied x = 8.0–1060.3 px. The local
frames now cover the same lifelines as the Java reference:

| Fragment | Lifelines spanned | Local x range (px) | Java x range (px) |
|---|---|---:|---:|
| Preprocessor error | User through Preprocessor | 30.6–331.0 | 10.0–362.8 |
| Parse warnings | CLI through Parser | 153.1–551.2 | 141.9–516.8 |
| Parse error | User through Parser | 30.6–551.2 | 10.0–516.8 |
| Normalizer error | User through Normalizer | 30.6–670.1 | 10.0–649.9 |

The local pipeline’s full SVG viewBox is 1049.9 × 1299.4 px.

The last two labeled external arrows are 28.6 px apart, compared with
41.6 px at the starting revision and 29.3 px in Java. The payment arrows are
at y = 64.4, 122.6 and 176.8 px. The `alt` and `else` intervals are 58.2 and
54.2 px, compared with 84.8 and 93.2 px at the starting revision and 53.6
and 44.3 px in Java. A single-line participant card is 28.8 px high in
these cases, compared with 40.8 px at the starting revision and about 30.5 px
in Java. The repeated card and its preceding gap add 34.8 px to the compact
view.

Compact placement preserves message and participant font sizes and the SVG’s
native scale.
Measured fonts, guard widths, nested activation clearance and labels on
parallel arrows account for the differences in the table. The Toy box uses
the measured title clearance supplied by sequence presentation.

The M4 layout uses rectilinear routes, measured participant envelopes and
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
