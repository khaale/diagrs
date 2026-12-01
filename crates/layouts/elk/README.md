# ELK Layered structural layout

M3 selects the native Rust ELK Layered adapter as the library default for the
structural family. The facade installs it as `elk` when a caller registers
`diagrs::structural_pipeline(font)` with the `structural-render` feature.

The adapter sends measured sizes and stable occurrence identifiers through the
[ELK JSON interface](https://eclipse.dev/elk/documentation/tooldevelopers/graphdatastructure/jsonformat.html).
It uses compound layout and fixed port sides. It requests
[root coordinates](https://eclipse.dev/elk/documentation/tooldevelopers/graphdatastructure/coordinatesystem.html)
for shapes and edges. The zero-sized native ports provide boundary anchors.
Each visible port's glyph is centered on its anchor. Native sizing reserves
space for measured port labels and their separation. Edge sections are joined
in source-to-target order and the endpoints are checked against the anchors.

## M3 evaluation

The downstream [structural render tests](../../../tests/pipeline-consumer/tests/structural_render.rs)
exercise these results with `elk-layout` 0.12.3:

| Case | Verified result |
|---|---|
| Two levels of packages with a labeled cross-boundary relation | Both ends attach to their specified component port sides. The measured edge label clears both endpoint boxes. |
| Edge local to a container | Its route and label use the same root frame as the nested nodes, including when a presenter specifies north and south port sides. |
| Unconnected ports | Measured labels on the same side are separated and fit inside the viewport. |
| Labeled self-loop | The label is laid out beside the loop in the root frame. |
| Single hidden directional link | The source is to the left of the target. An unsatisfied preference reports a warning with its origin. An unsatisfied required constraint produces an error. |
| Concurrent calls | Rank gaps follow their own 30 or 130 logical pixel setting. A subsequent call uses the configured default of 22. |
| Replacement engine | The same selected view resolves its visible component and relation to the same model objects and authored source with either engine. |

ELK met the candidate criteria on these fixtures, so Graphviz `dot` was not
needed for the default-engine decision. Exact geometry depends on the engine
and the measured font.

The engine defaults to 22 logical pixels between ranks and 20 between
nodes in a rank. The engine configuration and per-call layout options
both accept nonnegative finite overrides. The authored diagram direction
takes precedence. The first arrow direction selects the axis when the
diagram direction is absent. ELK then uses the frontend's default when
provided. PlantUML components supply a top-to-bottom default. Compatible hints
influence edge orientation during placement. The adapter checks every hint
against the result and reports unmet constraints with their source origins.
This keeps conflicts and hints on the other axis visible to callers.

The [paired component-ports example](../../../docs/compatibility/examples/component-ports.md)
exercises the native-size result. The measured text boxes for Input, Events
and Health clear the route strokes and fit within the canvas. Two routes to
Events share a final stem. The structural presenter marks the branch point
in the scene and keeps both placed routes and their exact port anchors.
On the vertical layout, an orthogonal bridge joins the two native boundary
points across the package gap.

In the [component-layout example](../../../docs/compatibility/examples/component-layout.md),
ELK places the measured Search label outside its interface circle. The adapter
keeps the terminal route segment on its original axis and moves its endpoint
from the engine's bounding box to the circumference. Other layout geometry
can differ from PlantUML.

## Native footprint

The viewport and the sides and bottom of a compound container have a
10-pixel inset. The top inset fits the measured header with 10 pixels
above and below it. Vertical compound diagrams without fixed-side
ports use ELK's simple node placement. This reduces cross-axis drift
between nested ranks. Diagrams with ports and horizontal diagrams retain
the standard placement strategy.

| Example | Previous diagrs | Vertical layout before spacing changes | Current diagrs | Java PlantUML ELK |
|---|---:|---:|---:|---:|
| Nested packages | 628 × 202 | 425 × 574 | 224 × 382 | 227 × 367 |
| C4 container | 326 × 134 | 121 × 320 | 109 × 248 | 107 × 247 |
| Light theme components | 864 × 189 | 372 × 604 | 201 × 392 | 235 × 397 |

Sizes are native viewport pixels rounded up to the PNG canvas. Previous
diagrs values come from the integrated gallery at `7e8c700`. The Java
comparison uses valid SVG from the pinned PlantUML 1.2026.2 oracle with
`-Playout=elk`. Font metrics, card dimensions and routing lanes can
differ. The port and style examples use ordinary Java PlantUML because
the Java ELK runs fail for those inputs. The authored left-to-right
[shared component example](../../../docs/compatibility/examples/m6-shared-component.md)
continues to place Billing to the left of Ledger.

```sh
cargo test --locked -p pipeline-consumer --features render --test structural_render
```
