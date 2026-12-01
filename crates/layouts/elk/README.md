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

## External compound routing evaluation

The unchanged shop and services benchmarks preserve all 10 and 21 relation
endpoint pairs. The analyzer recovers the shop storage endpoints as root
components. The services database and queue aliases become root interfaces.
PlantUML draws the authored database and queue shapes inside the data package.

The adapter's captured JSON was replayed byte-for-byte in Java ELK 0.10.0
and Rust `elk-layout` 0.12.3. On those shared inputs both produced the same
route counts, lengths and crossing counts for these two fixtures. Java's
nested output coordinates were converted to root coordinates before replaying
both outputs through the same adapter. The raw comparison counts only
intersections between orthogonal segments. The adapter orthogonalizes
diagonal joins before running its route search.

| Fixture | Raw orthogonal crossings, both backends | After adapter joins | After route refinement | PlantUML + ELK drawing |
|---|---:|---:|---:|---:|
| Shop | 6 | 11 | 7 | 0 |
| Services | 36 | 64 | 33 | 2 |

Restoring the data package membership alone, substituting the Java glyph
envelopes alone, and making both changes altered viewport and shaft lengths.
None changed the raw orthogonal crossing counts for these experiments.
Those controls isolate containment and the storage-node footprint with the
remaining measurements and ELK settings fixed. PlantUML's own graph
construction, sizing and settings can still differ.

The current candidate generator skips both titled fixtures. The services
interfaces are an additional exclusion. The 141-edge Enterprise holdout
exceeds the 32-edge retry cap. For comparison, a standalone experiment ran
the existing eight placements on each small fixture with the eligibility
exclusions lifted and kept the size cap. Both selectors saw the same
placements and retained the baseline. The trade-off selector allowed 10%
more bends or two additional bends, whichever was larger, and 5% more shaft
length when a placement removed at least 20% of crossings and at least two
crossings. Footprint, terminal, heading, label and unintended-contact
checks still applied.

| Experimental frontier | Crossings | Bends | Shaft length | Layout viewport |
|---|---:|---:|---:|---:|
| Shop, baseline | 7 | 20 | 2,164.3 px | 540.9 × 532.4 |
| Shop, best alternative | 1 | 10 | 1,302.6 px | 562.7 × 498.8 |
| Services, baseline | 33 | 54 | 8,777.8 px | 801.4 × 1,253.6 |
| Services, shortest alternative | 21 | 48 | 6,988.6 px | 608.5 × 1,121.6 |
| Services, fewest bends | 30 | 46 | 7,558.8 px | 608.5 × 1,126.6 |
| Services, fewest crossings | 19 | 50 | 7,445.2 px | 608.5 × 1,152.6 |

The services alternatives required a separate shape-aware check. Checking
an interface's own terminal against its rectangle rejected legal circular
attachments. Rechecking those segments against the measured circumference
found no intrusion for the entries above. The experiment still rejected
a candidate that crossed an edge label and another with an overlap.
Both selectors had the same valid frontier. The shop alternative with the
fewest crossings adds 170.4 px and four bends to Gateway → User Service.
The services alternative with the fewest crossings adds four bends to
Product Service → Cache and 131.6 px to User Service → Cache. Eight more
routing trials per fixture varied processing order and crossing penalties.
On the unchanged shop placement, ordering short routes first reached five
crossings within strict budgets. A four-crossing candidate added two bends
and 10 px but shared part of a shaft. Separately blocking overlaps kept a
five-crossing candidate. The selector and its eligibility rules remain
unchanged.

The fixed-anchor search now indexes the existing blocked tracks and
congestion costs on each bounded grid. The 60,000-grid-point limit and
the track cost formula are unchanged. In a three-process native debug
SVG timing run, the median Enterprise render fell from 17.699 s to
1.858 s, with byte-identical SVG and the same 1,050 proper crossings.
The benchmark's PlantUML + ELK drawing has 657 crossings on this holdout.
Shop and services were also byte-identical. Their medians were 59 → 44 ms
and 95 → 79 ms. The performance acceptance check used a 3 s median budget
on the Enterprise holdout and byte-identical SVGs for all three.

The ETL graph hit a hierarchical-port ordering failure on the same JSON in
both backends. On native builds with panic unwinding, the adapter retries
that specific error once with ELK crossing minimization disabled. The retry
keeps the measured graph and options and reports a layout warning on
success. Its output contains all 45 measured edges and has 272 crossings.
The three-run median was 563 ms for a completed SVG. The underlying Rust
panic hook can still emit its message to stderr during a recovered run.
The browser's default Wasm target aborts on this panic before the retry.
Other returned layout errors propagate.

### Spring placement crossover

The captured PlantUML layout call supplied 41 nodes and 40 labeled edges.
The captured diagrs call supplied 37 nodes, 36 edges and 30 edge labels.
Java and Rust placed the exact PlantUML input at 1,980 × 1,506 with 112 raw
bendpoints and the same root node positions. Setting `SIMPLE` on its
compound nodes gave 1,422 × 2,086 and 318 raw bendpoints in both engines.
The diagrs `SIMPLE` input gave 1,246 × 2,000 in Java and 1,246 × 1,980 in
Rust, with 278 raw bendpoints each. Removing the compound setting gave
2,065 × 1,796 and 154 raw bendpoints in both.

The default compound placement was evaluated as one offline candidate
against the same diagrs measurements, adapter and output. Spring remains
outside the automatic 32-item retry cap. The measurements below include
every final shaft, including links without arrowheads.

| Rust Spring profile | Final crossings | Bends | Total shaft length | Final SVG | Shaft intrusions into label clearance |
|---|---:|---:|---:|---:|---:|
| `SIMPLE` | 98 | 140 | 23,846.5 px | 1,422.7 × 2,107.4 | 4 |
| Default placement | 95 | 88 | 28,710.0 px | 2,065.0 × 1,837.2 | 2 |

Both profiles place all 30 measured edge labels. The final default candidate
has unintended contacts and exceeds the width, area and length budgets.
Median elapsed for three two-process native replays, including ELK layout,
adapter routing and SVG export, was 425 ms for `SIMPLE` and 368 ms for
default placement. The raw bendpoint drop is much larger than the final
crossing improvement. The current placement rule remains in use.

## Dense parallel shafts

After fixed-anchor routing, the adapter can move an internal run sideways
to separate parallel strokes. It adjusts the two adjacent legs in the
same direction they already travel. The first and last legs keep their
existing length up to the 8 px clearance needed for an arrow marker.
Both terminal points, node positions and edge labels stay fixed. Shifted
shafts avoid foreign terminal approaches. The pass skips labeled shafts and avoids card
bounds, headings, port glyphs and all measured labels. A move cannot pass
a previously ordered neighboring run, introduce a contact or increase
crossings with a foreign segment. It can add up to 12 px of shaft length
per edge without adding bends.

The pass evaluates up to 256 qualifying runs on layouts with 32–256
visible edges and at most 4,096 route points. It checks up to three
6-pixel offsets on each side. Runs shorter than 30 px stay in place.
The algorithm keeps the existing drawing when the corridor has no
available lane under these limits.

The pinned Enterprise source has 141 authored relation pairs. All match
both renderers. The actual PlantUML layout call includes four additional
note nodes and their association edges. Diagrams in diagrs paint those
notes as annotations. The input also produces one unsupported diagnostic
for `skinparam componentStyle rectangle`, which affects the glyph
comparison. On the byte-identical measured diagrs JSON, Java ELK 0.10.0
and Rust `elk-layout` 0.12.3 had identical viewport dimensions and 1,204
raw bendpoints each. Six nodes differed in position after conversion to
root coordinates. Pricing and Review exchanged order. Before adapting the
routes, Rust and Java already had 16,307.5 and 16,317.5 px of shared
orthogonal shaft on that measured input. Each had 148 diagonal segments.
Each of the 141 authored edges exports a single ELK section. Converting
the diagonal segments to orthogonal elbows produces 2,319 proper crossings
and 344,948 px of shared shaft before refinement. The fixed-anchor search
removes most shared geometry. It can still leave unrelated lines close
together along its obstacle cuts.

| Enterprise native SVG | Shafts | Crossings | Bends | Shared shaft px | Parallel pair length below 6 px | Viewport |
|---|---:|---:|---:|---:|---:|---:|
| Integrated diagrs before | 141 | 1,155 | 608 | 550.9 | 46,012.7 | 3,660.2 × 4,539.0 |
| Diagrs with lane separation | 141 | 1,155 | 608 | 444.3 | 31,090.5 | 3,660.2 × 4,539.0 |
| Pinned PlantUML + ELK | 141 | 657 | 500 | 0.0 | 0.0 | 8,055 × 3,319 |

Enterprise has no changes to terminal points or measured labels and no
order swaps among parallel runs that share a longitudinal span before
and after. API Gateway → Service Mesh and Secret Manager → Auth Service
separate from 4.86 to 10.86 px across a 2,536.8 px common span. Daily Reports
Job's two branches separate from 3.95 to 9.95 px. The 42.8 px shared run
between Image Recognition → S3 - Images and Logging Aggregator → S3 - Logs
splits into distinct tracks 6 px apart. The fixed viewport still leaves
tight corridors and existing crossings, including the User Service
database and Kafka tracks. Reordering the initial queue by route length
and raising crossing penalties reduced some total crossing counts but
introduced new shared pairs and moved terminal attachments on this input.

The separate 36-edge Spring fixture reduces near-parallel length from
3,143.2 to 3,059.1 px with unchanged crossings, bends and viewport. ETL
remains unchanged. The checked acceptance snapshot records both shared
length and near-parallel length for comparable fixtures. These metrics
sum the longitudinal overlap of distinct shaft segments. Near-parallel
length includes coincident segments. Neither metric counts arrowheads
or frame edges.

Five alternating native timing pairs measured the Enterprise wall median
at 2.002 → 2.043 s in debug and 205 → 209 ms in release. ELK changed
from 103 → 102 ms in debug and 17 → 16 ms in release. Adapter medians
were 1.489 → 1.522 s and 136 → 139 ms, respectively. The bounds above
apply independently of wall time.

## Wide placement for dense compound graphs

The Enterprise inputs use top-to-bottom layering and include the same
143 authored nodes in the same sibling order and containment. PlantUML
adds four attached note nodes and assigns 49 of the 141 authored relations
to nested ELK containers. The diagrs input lists all 141 at the root.
On the same Rust backend, moving the relations to their nearest common
container and matching PlantUML's per-container relation order produced
the same geometry. PlantUML also sends an inline placeholder label of
unspecified size on each relation. Replaying those placeholders changed
the layer geometry and made the compact result taller. The measured
diagrs input retains real labels when present. Its authored Enterprise
links are unlabeled.

The fixed-side option on portless nodes was a larger factor than input
ordering. Removing only that option from the measured diagrs input, and
adding only that option to the actual PlantUML input, gave these raw
results on Java ELK 0.10.0 and Rust `elk-layout` 0.12.3. Crossings in this
table include diagonals and exclude arrowheads, contacts and frame edges.

| Raw input and one-option change | Diagonal segments (Java / Rust) | Proper crossings (Java / Rust) |
|---|---:|---:|
| diagrs measured input | 148 / 148 | 3,621 / 3,615 |
| diagrs input without fixed-side constraints | 0 / 0 | 687 / 702 |
| Actual PlantUML input | 0 / 0 | 657 / 618 |
| PlantUML input with fixed-side constraints | 134 / 134 | 2,647 / 2,595 |

With SIMPLE and free implicit sides, the existing adapter changed the
702 raw Rust crossings to 911 final crossings while shortening the shafts.
With standard node placement, changing the same single option lowered raw
bendpoints from 760 to 482. Trying to enforce model order on nested
compounds failed in ELK. At the root, the order preference increased final
crossings. Larger node spacing alone widened the diagram with little
change in final crossings. Some wide placements sent shafts through
package headings despite the improvement in raw crossings.

The structural adapter can run one wide alternative for vertical
compound graphs with 33–256 edges, up to 256 nodes and a budget of 4,096
route points per result. Port-bearing graphs, interfaces, edge labels,
self-loops and local direction hints keep the primary path. The
alternative uses standard node placement, longest-path layering and free
implicit sides. It preserves measured sizes, containment, flow direction,
and caller spacing. Four extra pixels under each header leave room for
the existing terminal stub and its clearance. The adapter holds clear
ELK shafts fixed and uses the existing grid to repair up to 32 unsafe
shafts. The primary result is retained if repairs leave any obstacle
intrusion, if final shafts overlap or touch, or if the wide result fails
the quality limits. It must cut proper crossings by more than 25%, keep
or reduce bends, and stay within 130% of the shaft length and 165% of the
layout area.

| Enterprise native SVG | Proper crossings | Bends | Total shaft px | Shared px | Parallel pair length below 6 px | Viewport |
|---|---:|---:|---:|---:|---:|---:|
| Primary (lane separation) | 1,155 | 608 | 244,405.1 | 444.3 | 31,090.5 | 3,660 × 4,539 |
| Wide placement and selective repair | 567 | 544 | 314,332.3 | 0.0 | 840.6 | 8,736 × 3,078 |
| Pinned PlantUML + Java ELK | 657 | 500 | 400,360.5 | 0.0 | 0.0 | 8,055 × 3,319 |

The selected placement leaves 126 shafts as exported by ELK and repairs
15. Its raw result has 548 crossings and 532 bends. The repairs clear
16 padded heading intersections. All 141 endpoint occurrence pairs and
their containment survive. The wider drawing gains about 62% in canvas
area and 29% in total shaft length compared with the primary result.
The pinned PlantUML canvas is within 1% of the wide drawing's area.
Other shapes and measured annotations differ between renderers. The
Spring, ETL, Microservices and E-commerce outputs are byte-identical to
those from the primary engine. A label-free replay of the Spring
topology also retains the primary result. In 11 alternating runs of the
release SVG observer, the Enterprise median was 204 ms for the primary
result and 240 ms with the additional placement and evaluation.

## Compact alternatives with flexible implicit sides

For a vertical compound graph with 8–64 visible relations and no authored
ports, the adapter can try standard and SIMPLE node placement with
unconstrained implicit sides. Both variants retain measured relation
labels, requested spacing, ranks and local direction hints. The primary
geometry remains the comparison baseline. An alternative must have
fewer proper crossings, no additional bends or shaft length, and at most
5% growth in placement area. It must keep each child inside its placed
parent. Candidate repairs preserve clear shafts, prefer to keep labels
already clear of every shaft in place, and move blocked implicit
terminals only along the same compound face. Relation labels that need to move are
repacked beside their own shafts. The existing wide alternative for large
unlabeled graphs remains separate.

The pinned Shop and Services inputs respectively contain 10 and 21
authored relations. Releasing virtual port order with standard placement
eliminates Shop's six crossings. SIMPLE gives the best accepted Services
layout and reduces crossings from 37 to 10. Standard placement and repair
recover ETL's hierarchy under both resource policies. With fixed sides,
the layer sweep reports a hierarchical-port count error. Its sweep-free
fallback leaves child bounds outside their parents. In the bundled run,
the Error Handler frame itself extends 352 px below the declared SVG
viewport. Extended renders of the chosen replacement show that both the
frame and the painted diagram fit. Spring's three implicit REST interface
stems use separate tracks around the measured external label. Their
projected geometry participates in the crossing and clearance checks.

The following native SVG measurements use the same source with the
integrated shape presenter at `4512fd7`. Java uses the pinned
PlantUML 1.2026.2 + ELK 0.10.0 oracle. Counts include the authored
relationship shafts and exclude note leaders.

| Fixture and resource policy | Viewport before → after (px) | Proper crossings before → after | Bends before → after | Java crossings / bends |
|---|---:|---:|---:|---:|
| Spring with bundled libraries | 1496 × 2087 → 1678 × 1530 | 120 → 22 | 166 → 78 | 22 / 106 |
| Spring without grants | 1544 × 2112 → 1736 × 1561 | 98 → 27 | 154 → 90 | 22 / 106 |
| Shop | 541 × 706 → 521 × 545 | 6 → 0 | 18 → 16 | 0 / 14 |
| Services | 603 × 1674 → 598 × 1318 | 37 → 10 | 56 → 36 | 2 / 62 |
| ETL with bundled libraries | 2332 × 2771 → 1942 × 2618 | 363 → 31 | 326 → 92 | 28 / 136 |
| ETL without grants | 2369 × 2855 → 2074 × 2809 | 373 → 39 | 334 → 98 | 28 / 136 |

PlantUML sends four attached note nodes to ELK on Spring and five on ETL.
Diagrs measures these notes in the structural presenter and places
them after layout. The presenter now finds clear positions on the
authored side using the painted orthogonal shafts as obstacles. Document
bands and notes intentionally placed over an element keep their original
placement behavior. The note body can move within its side, which can
lengthen its leader.

## Native lanes and attached notes

A compact fixed-anchor shortcut sees both already-processed and still-native
neighboring shafts. It cannot add proper crossings, contacts, or shared
parallel length within six pixels against any one neighbor. Shorter paths
and fewer bends are still useful where that lane comparison and measured
clearance agree. Actual shape intrusions are repaired separately with the
clear lanes reserved and higher costs for crossings and close parallel runs.
If guarded repairs fail, the adapter can retry clearance on the same
placement. That retry can restore an original lane if its terminals,
clearance, label and interactions with the final neighbors permit it.

In the captured earlier Spring configuration, ordinary shortening accepted
the two crossings between SecurityConfig's three controller relations
because the proposed routes kept or reduced their length and bends. Earlier
routes contributed congestion costs, while unprocessed routes did not.
The replays measured 14 → 20 crossings overall and 118 → 1,250 px of
parallel length below six pixels in that fixed-anchor pass. Services measured
2 → 12 crossings and 0 → 699 px. ETL measured 22 → 30 and 0 → 775 px.
The same input and Rust backend produced both sides of each stage comparison.

The adapter can try a separate ELK input for measured single-target structural
notes. It adds root-level body nodes and attachment edges after authored
relationships, keyed by annotation index. The sampled PlantUML layout uses
incoming edges for left/top notes and outgoing edges for right/bottom notes.
This preserves authored side along the layering axis. Across that axis,
a centered note can still lead into the target from an adjacent rank. A body
on the opposite side fails the candidate check. The adapter can choose the
matching axis for a relationship-free graph with a common note side and no
authored orientation. It retains measured labels and the original graph
hierarchy. In Spring, both inputs have 30 measured relation labels. Replays
adding the six empty ordinary association labels and four empty note-edge
labels without dimensions produced the same layout.

Only the original structural view nodes and relations participate in semantic
inspection. The presenter paints accepted note geometry with its existing
rich text and markers, with the leader attached to the painted target
outline. Over-notes, multi-target notes, free notes, document bands, and
engines without note placement retain scene placement. Before adopting a
candidate the adapter checks note bodies, leaders, labels, compound bounds,
and viewport clearance. Proper leader/shaft crossings can remain, while
coincident strokes or contacts away from a shared terminal reject the
candidate. The note search uses at most two extra ELK calls for up to 16
notes, 96 structural nodes and 64 relationships. Its second attempt favors
authored node order and is limited to cross-axis notes that fit the
footprint budget. When a full ELK note candidate fails, the adapter can
place the same measured bodies and attachment leaders around the accepted
structural geometry. It searches bounded slots on the authored side and
scores clear routes by length, shaft crossings and added viewport margins.
A centered incoming note can use the same search while the other accepted
notes stay in place. The viewport includes the new geometry, and any
translation applies equally to cards, labels, shafts and leaders.

| Native SVG, same source | Viewport before → after (px) | Crossings | Bends | Parallel length below 6 px |
|---|---:|---:|---:|---:|
| Spring bundled | 1687 × 1505 → 1515 × 1534 | 22 → 15 | 82 → 108 | 1,194 → 82 px |
| Spring without grants | 1747 × 1572 → 1743 × 1544 | 29 → 16 | 96 → 106 | 632 → 59 px |
| Services | 598 × 1318 → 735 × 1030 | 10 → 3 | 36 → 46 | 692 → 8 px |
| ETL bundled | 1958 × 2614 → 1942 × 2627 | 32 → 20 | 94 → 104 | 1,322 → 1 px |
| ETL without grants | 2101 × 2820 → 2198 × 2802 | 37 → 24 | 98 → 106 | 866 → 166 px |
| Shop | 521 × 545 → 521 × 545 | 0 → 0 | 16 → 16 | 0 → 0 px |

Counts exclude note leaders. Since the guarded route refinement, neither
placed cards nor relationship shafts have moved relative to each other in
these fixtures. The three bundled Spring security routes still finish with
zero internal crossings. The OpenAPI note now sits entirely west of the
REST interface in both grant profiles, as in pinned Java. Its bundled
leader adds two proper shaft crossings. Java puts the body west and above
the interface, while diagrs uses the available west channel near its rank.

| Native SVG notes | Placed notes | Leader length before → after (px) | Leader/shaft crossings before → after |
|---|---:|---:|---:|
| Spring bundled | 4 → 4 | 619 → 981 | 1 → 3 |
| Spring without grants | 0 → 4 | 564 → 611 | 3 → 2 |
| ETL bundled | 0 → 5 | 2,223 → 1,922 | 11 → 3 |
| ETL without grants | 0 → 5 | 2,454 → 2,021 | 12 → 2 |

The note table compares with 9d9ea1f. Note bodies were painted in every
earlier render. Only those that came from the layout adapter count as
placed notes here. Pinned Java ELK 0.10.0 in PlantUML 1.2026.2 paints
about 1,776 px of leaders for Spring and 5,017 px for ETL. Diagrs uses
Rust ELK 0.12.3. Replaying full note graphs with alternative ordering,
ranking and alignment did not produce an ETL placement that satisfied
the footprint and routing budgets together. ETL uses the fixed-geometry
pass for all five notes, including on the hierarchical-port recovery
path. Extended viewports show that the cloud contours and visible
connectors stay inside the SVG canvas in both grant profiles.

## Native footprint

The viewport and the sides and bottom of a compound container have a
10-pixel inset. The top inset fits the measured header with 10 pixels
above and below it. The primary layout for vertical compound diagrams
without fixed-side ports uses ELK's simple node placement. This reduces
cross-axis drift between nested ranks. Diagrams with ports and horizontal
diagrams use the standard placement strategy.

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
