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
| Concurrent calls | Rank gaps follow their own 30 or 130 logical pixel setting. A subsequent call uses the configured default of 52. |
| Replacement engine | The same selected view resolves its visible component and relation to the same model objects and authored source with either engine. |

ELK met the candidate criteria on these fixtures, so Graphviz `dot` was not
needed for the default-engine decision. Exact geometry depends on the engine
and the measured font.

The engine accepts nonnegative finite rank and node spacings. Rank spacing
applies between layers and node spacing between nodes in a layer. The first
directional hint selects the layering axis for the diagram. Compatible hints
influence edge orientation during placement. The adapter checks every hint
against the result and reports unmet constraints with their source origins.
This keeps conflicts and hints on the other axis visible to callers.

The [paired component-ports example](../../../docs/compatibility/examples/component-ports.md)
exercises the native-size result. The measured text boxes for Input, Events
and Health clear the route strokes and fit within the canvas. Two routes to
Events share a final stem. The structural presenter marks the branch point
in the scene and keeps both placed routes and their exact port anchors.

```sh
cargo test --locked -p pipeline-consumer --features render --test structural_render
```
