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
The routed shafts use a clear orthogonal channel across the package gap.

In the [component-layout example](../../../docs/compatibility/examples/component-layout.md),
ELK places the measured Search label outside its interface circle. The adapter
keeps the terminal route segment on its original axis and moves its endpoint
from the engine's bounding box to the circumference. Other layout geometry
can differ from PlantUML.

## Route refinement

ELK lays out the measured graph, reserves edge label space, and assigns
terminal anchors. Compound boundary sections arrive in root coordinates.
Comparing the raw Rust ELK result with the original gallery at `aaedb37`
showed that most detours were already in the native routes. The adapter's
orthogonal bridge added turns where the native sections had a diagonal.
Removing labels from ELK shortened some routes and changed placement.

The adapter first searches orthogonal channels with the original anchors.
The search penalizes turns, shared strokes and crossings. It retains the
existing route when a candidate exceeds the original length or bend budget
or when its label cannot be placed. A wide label beside a routed shaft can
extend the canvas margin while all node coordinates stay fixed.

With those routes fixed, the adapter checks whether implicit attachments on
opposing sides of two rectangular leaf nodes can share a simpler lane.
That lane must clear shapes, headings, port glyphs, labels and finalized
routes. It must leave room for its label beside the shaft within the native
canvas. The native sides, node positions, explicit port anchors and circular
interface contacts remain fixed. Shafts can cross container borders. The
adapter recalculates the label margin from the final label positions.

| Gallery example | Shaft bends before → after | Shaft length before → after |
|---|---:|---:|
| `m6-theme-component`, authorize payment | 10 → 4 | 640.7 → 214.5 px |
| `m6-theme-component`, record | 4 → 0 | 100.9 → 59.6 px |
| `component-styles`, send to receive | 10 → 2 | 472.6 → 472.6 px |
| `project-puml-architecture`, 13 edges | 86 → 30 | 7,287.0 → 3,577.7 px |

The dense fixture checks each route against its length and turn budget. It
also checks for shared strokes, reversals, entry into unrelated cards and
headings, and junction markers on unrelated edges. The architecture SVG
went from nine to eight interior shaft crossings. Both revisions had
zero shared strokes and zero endpoint contacts between distinct shafts. A separate
branching regression checks that shifting an implicit attachment cannot
change a later grid choice and introduce a shared shaft.

| Follow-up from `3266fe5` | Shaft bends before → after | Shaft length before → after |
|---|---:|---:|
| `project-puml-architecture`, 13 edges | 30 → 20 | 3,577.7 → 3,353.5 px |
| AST → Normalizer | 2 → 0 | 27.0 → 22.0 px |
| Normalizer → Renderer | 2 → 0 | 34.8 → 22.0 px |
| Renderer → Outputs | 4 → 0 | 206.9 → 115.2 px |
| `m6-theme-component`, authorize payment | 4 → 0 | 214.5 → 182.0 px |
| `m6-theme-component`, record | 0 → 0 | 59.6 → 59.6 px |
| `component-styles`, send to receive | 2 → 2 | 472.6 → 472.6 px |
| `nested-packages`, order label | 4 → 0 | 193.1 → 184.8 px |

The direct backend comparison fed the same captured production JSON bytes
and options to Java ELK 0.10.0 from the PlantUML 1.2026.2 oracle and Rust
`elk-layout` 0.12.3. Eclipse ELK's 0.10.0 JSON exporter writes
parent-relative shapes and container-relative edges despite the root-coordinate
options in the input. The comparison translates Java output into the root
frame before comparing absolute positions. Both engines use diagrs measurements. The paired native
PlantUML images use the oracle's own measurements and graph construction.

| Raw backend configuration | Architecture Java / Rust width | Theme Java / Rust width |
|---|---:|---:|
| `SIMPLE` | 525.5 / 525.5 px | 200.5 / 200.5 px |
| `BRANDES_KOEPF` | 781.0 / 771.0 px | 319.2 / 319.2 px |
| `LINEAR_SEGMENTS` | 1,016.9 / 1,011.7 px | 319.2 / 319.2 px |

The raw theme geometry agrees across the two engines within 0.000004 px
in these three configurations. For architecture under `SIMPLE`, both engines report 68
interior waypoints and 9 diagonal segments that the adapter must make
orthogonal. Java placement is 8 px taller, and its raw Normalizer to
Renderer shaft is 18 px longer. `BRANDES_KOEPF` straightens the two short
rank gaps but widens the diagrams. Its `favorStraightEdges` option leaves
these outputs unchanged. Both engines failed to lay out the probes using
`NETWORK_SIMPLEX`. Omitting the theme labels reduces native backend height
from 392.0 to 316.8 px. Putting them at the tail changes the footprint to
217.0 × 352.0 px and still leaves the compound detour in the raw shaft.
Keeping the existing placement profile and moving implicit anchors removes
that detour. The label fits in the native 201 × 392 px canvas next to the
straight shaft.

## Compound channels

Layer Sweep and the normal rank assignment can place sources in an order
that forces crossings before shafts reach the next package. Reordering
already fixed shafts cannot always remove those crossings. A probe of the
architecture graph left all eight crossings with the ordinary routing
profile. Alternative ordering seeds alone reached one crossing. Changing
rank assignment moved Language Service ahead of Preprocessor and
Diagnostics + Theme, opening an inward approach to Parser.

When the finished default layout still crosses on a vertical compound
graph, the adapter can retry with longest-path ranks and different ordering
tie breaks. It tries eight fixed seeds on graphs up to 32 nodes and
32 edges. The profile uses 5 px edge spacing between ranks and 12 px
within ranks. It keeps the configured rank and node spacings. The retries
are skipped for explicit ports, circular interfaces, annotations and
authored relation directions.

A candidate must reduce the number of proper shaft crossings. It may grow
a viewport dimension by at most 15% and the viewport area by at most 5%.
Candidates also keep the original total bend and length limits and
are rejected for touching shafts or geometry that misses shape, heading
or label clearance. The adapter ranks viable alternatives by crossings,
bends and total shaft length. The final alignment pass can keep a single
existing crossbar and extend its legs to the same card faces. The shorter
two-turn route must clear all finalized shafts and geometry and leave
room for its own label.

| Architecture fixture | Proper crossings | Shaft bends | Shaft length | Native PNG |
|---|---:|---:|---:|---:|
| diagrs at `8e527f4` | 8 | 20 | 3,353.5 px | 526 × 1,005 |
| diagrs with compound channels | 0 | 8 | 2,336.4 px | 601 × 901 |
| Committed PlantUML 1.2026.2 + ELK | 0 | 16 | 2,391.9 px | 544 × 929 |

There are 13 shafts in each rendering. LSP → Language Service and
Preprocessor → Parser are straight. Language Service → Parser has two
turns. Diagnostics + Theme → Renderer keeps two turns and its shaft
grows from 401.8 to 482.0 px because the new rank puts its source farther
left of Renderer. Shaft metrics exclude arrowheads, borders and headings.
The structural test reports crossings, contacts, common terminals and
shared strokes by their edge names and root coordinates. It counts separate
crossings between the same two edges.
The regenerated theme, style, port and nested-package previews match the
previous native SVG and PNG files.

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
