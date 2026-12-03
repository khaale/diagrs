# PlantUML structural layout engines

The native CLI, PlantUML compatibility CLI and browser package use
`graphviz-rust` by default for PlantUML Component, Class, Object, Use Case,
Deployment and [State](plantuml-state-graphviz.md), including nested graphs.
Sequence, Activity, Timing, Files and structured data use their family engines.

| Host | `graphviz-rust` | `graphviz` |
|---|---|---|
| macOS native | Bundled, built and run on Apple Silicon | Explicit. Verified on Apple Silicon with Graphviz 14.1.5 and matching plugins |
| Linux native | Bundled in the CLI build configuration | Explicit. Requires Graphviz 13+ and matching plugins |
| Windows native | Bundled in the CLI build configuration | Unavailable |
| Browser WASM | Bundled, built for `wasm32-unknown-unknown` | Unavailable |
| Rust library | Enable `graphviz-rust` with the built-in structural pipelines. With `plantuml`, this becomes the default for these six PlantUML families | Enable `graphviz` on macOS and Linux, or register `diagrs::graphviz::Graphviz` in a compatible pipeline |

Select ELK with `diagrs render --layout elk`, an authored
`!pragma layout elk`, or a Rust application default. The one-call override
takes precedence over the source pragma, followed by the application default
and the library default. The native Graphviz engine key is `graphviz`.
A library build without `graphviz-rust` defaults to ELK in these pipelines
and reports an unavailable engine for an explicit `graphviz-rust` request.
The built-in library default for other notations in those pipelines is ELK.

The selected engine supplies the layout result or diagnostic. An authored
request links a diagnostic to its pragma. The exporter uses the resulting scene
and reports any export error directly. [Engine selection](../architecture.md#layout-and-output)

The native adapter opens `libgvc` at runtime and resolves `libcgraph` functions
through the same installation. Graphviz discovers its dot layout and core
JSON geometry plugins. The adapter checks the runtime version before using
the `gvRenderData` ABI introduced in Graphviz 13. The loader checks platform
library names and standard Homebrew or MacPorts locations. For another
installation set `DIAGRS_GRAPHVIZ_LIBRARY` to the absolute path of its `libgvc`.
Graphviz uses `GVBINDIR` to select a nonstandard plugin directory. These are
process settings for a trusted host installation. The adapter uses the same
context for successive requests and serializes native calls. The application
binaries require no Graphviz library at startup. [Graphviz library API](https://graphviz.gitlab.io/graphviz/doxygen/group__gvc__api.html) · [JSON geometry format](https://graphviz.org/docs/outputs/json/)

## Pinned comparison

The reference is [Java PlantUML 1.2026.2, build `bb8550d`](../../tests/plantuml-baseline/README.md),
run with OpenJDK 17 and Graphviz 14.1.5. Each ELK oracle input adds only
`!pragma layout elk` after `@startuml`. The diagrs runs use the same measured
input for both adapters. The [public fixtures](../../tests/pipeline-consumer/fixtures/classic-layout)
contain synthetic names and graphs. Checkout reuses the
[Use Case baseline fixture](../../tests/plantuml-baseline/cases/m7p-use-case/input.puml).

| Input | Java conventional / ELK SVG viewport | diagrs Graphviz / ELK SVG viewport | Observations |
|---|---|---|---|
| Checkout | 313×321 / 314×312 | 364×346 / 331×329 | In both engines the actor is above the system, and Pay is above Verify card and Send receipt. The extend arrow points back to Pay. Graphviz approaches the actor from the side, leaving its label clear. |
| Class | 702×214 / 240×528 | 618×220 / 653×192 | Both diagrs layouts honor the measured left-to-right axis and the hidden Request-before-Dispatch constraint. Graphviz has a smooth, visible return arc but the `revise` label meets the Fulfillment frame. ELK wraps the return around the left side and the lower stems run close to the group edges. |
| Component with ports | 661×229 / error image | 592×213 / 606×153 | The Java ELK path fails while painting ports, despite exit status 0. Both diagrs engines keep the same west Request and east Reply anchors on Gateway and place Archive after Gateway. Graphviz gives the shafts room inside Gateway. Request's exterior label is closer to the parent package frame in Graphviz. |
| Component without ports | 546×229 / 167×402 | 503×241 / 512×153 | Both diagrs engines retain the nested frames and measured horizontal flow. Java ELK lays out this input vertically. |
| Deployment | 263×401 / 229×410 | 238×414 / 149×525 | Both diagrs engines keep Agent inside Rack and Campus and place Collector below Agent. Graphviz arcs the cyclic return to Agent around the right, leaving the Campus heading clear. ELK puts Relay above Campus and uses a longer return. |

The fixtures exercise nested containment, cycles, visible labels and hidden
ordering. PlantUML's directional syntax is normalized before either diagrs
adapter sees it. In particular, the one-dash `down` hints in the two
left-to-right fixtures measure as rightward constraints. The comparison
asserts those constraints, port ownership and the semantic endpoints of the
Checkout links. Choosing the rank axis independently of the sign of a
relative edge hint keeps Checkout top-to-bottom. The reversed `extend` edge
can then rank down while painting its arrow toward Pay.

Graphviz reserves measured node and edge label sizes and uses cluster frames
and terminal proxies for compounds. Explicit port anchors are projected to the
measured side. The adapter can add a terminal segment to connect an anchor to
a native spline. Group and port placement can require a longer stem since dot
ranks the proxies inside the cluster. Dot treats directional edges as rank
pressure, so cycles and orthogonal ordering can defeat a preference. The
adapter reports unsatisfied preferences and fails unsatisfied required
directional constraints. Port labels and note fallback geometry can require
more clearance in dense graphs. For a self-relation on a compound, dot
routes on a terminal sized from the placed frame in a separate pass and the
adapter translates that loop back to the compound. The shared scene paints
endpoint decorations from route tangents and retains cubic subpaths.
Relationship note anchors skip gaps between those subpaths. ELK supplies
its existing polylines to the same SVG and PNG exporters.

## Explicit PlantUML Component ELK

A source pragma or render override that explicitly selects built-in ELK for
a PlantUML Component diagram uses the [common preparation](#common-graph-preparation-and-heading-clearance)
below. The initial evaluation qualified standard Layered placement, free
implicit attachment sides, natural compound sizes and measured relationship
labels on small vertical graphs. [Synthetic inputs](../../tests/pipeline-consumer/fixtures/plantuml-elk) · [Geometry and selection tests](../../tests/pipeline-consumer/tests/plantuml_elk_fidelity.rs)

The Java 1.2026.2 oracle passes measured link labels and sets compound top
padding from heading height. Its cluster label is a traversal placeholder.
It paints native ELK sections with terminal corrections. Removing Java's
inline flag from the edge left coordinates and label positions unchanged in
three captured inputs. Moving the flag onto the label changed all three.

| Private evaluation case | Java ELK SVG | diagrs ELK before → after | Observation |
|---|---:|---:|---|
| #098, nested components and cross-frame links | 729×566 | 569×911 → 565×589 | Seven visible routes. Proper crossings dropped from 3 to 0 and shaft bends from 22 to 14. The nested heading fits beside the component symbol. |
| #002, actor and multiline links | 441×662 | 441×749 → 441×653 | Eight visible routes. Proper crossings dropped from 1 to 0. A repaired implicit actor shaft meets the glyph's side and avoids the group heading. |
| Spring Boot | 2073×1649 | 1515×1624 → 1515×1624 | Identical diagrs SVG and native PNG bytes. |
| Enterprise | 8055×3319 | 7545×3134 → 7545×3134 | Identical diagrs SVG and native PNG bytes. The unconstrained prototype increased crossings on this graph. |

Viewports are rounded to logical pixels. Native PNGs confirm the visible
routes and heading clearance. Font metrics, wrapping and exact geometry
vary between the two renderers. The explicit-port Java run produced an
error image from `EntityImagePort`. The two diagrs revisions produced
identical SVG and native PNG bytes for that input. The verified left-to-right
and local-direction holdouts also matched their previous explicit ELK bytes.

The before/after DOT check compared 90 exact SVG and native PNG artifacts
across ordinary selection, explicit native Graphviz and explicit Rust
Graphviz. It covered nested Component and State, Class member anchors,
explicit ports, and authored rank and spacing. Both synthetic ELK fixtures
also displayed in the packed browser build with SVG and PNG bytes matching
the native CLI. The three 305-input PlantUML replays retained 287 default,
302 portal and 303 C4 successes. The SVG bytes matched the baseline and
matched singleton output in ordered chunked and full batches.

### Axis, ranking and label sizing

Explicit built-in Component ELK follows the authored diagram orientation and
uses vertical flow by default. Local direction modifiers and reversed arrow
spellings determine the endpoint order sent to ELK. Routes, ports, row
attachments, endpoint labels and decorations retain their semantic source and
target. Local directional preferences still produce a source-linked warning
when placement cannot satisfy them. This policy also applies outside the
compact profile.

Relationship labels are unwrapped by default and retain authored line breaks.
An authored `maxMessageSize` applies a width limit. `wrapMessageWidth` takes
precedence when both skin parameters are present. Placement and painting use the same
measured lines. Line breaks near the width limit can differ with the
renderer's font metrics.

The increment was compared against diagrs `b9702e9` and Java PlantUML
1.2026.2 in both SVG and native PNG.

| Case | diagrs SVG at `b9702e9` → updated | Verified behavior |
|---|---:|---|
| #001 | 2410×374 → 2410×374 | Retains the authored left-to-right orientation and both export hashes. The pinned Java adapter lays out this input vertically. |
| #002 | 441×653 → 440×655 | Both left-directed rank pairs match Java. The eight visible shafts have zero proper crossings and 19 bends, down from 23. The two pairs still generate local horizontal preference warnings. |
| #023 | 1732×295 → 1008×573 | All five vertical layers have the same membership as Java. |
| #098 | 565×589 → 713×534 | All seven link labels are single-line by default, as in Java. At width 60, both renderers produce 3, 2, 4, 2, 2, 2 and 2 lines. Both retain explicit breaks in the synthetic control. The seven shafts have zero proper crossings and 12 bends, down from 14. |
| Spring Boot | 1515×1624 → 1515×1624 | Both diagrs exports match the baseline bytes. Java and Rust ELK match when given the same Java graph. Java's note nodes change the layout, and note parity remains open. |
| Enterprise | 7545×3134 → 7545×3134 | Both diagrs exports match the baseline bytes. Java and Rust ELK still diverge on the same captured input, including a replay that removes note nodes. The Java PNG reaches its width limit. |

Against this increment's baseline, all 90 SVG and native PNG DOT artifacts
matched byte for byte across 15 holdouts and three engine selections. An
additional 28 artifacts matched for generic ELK family renders, Sequence and
Activity, explicit ports, standalone side notes and the compact-profile controls. The dedicated
pipeline and adapter tests check reverse-arrow decoration order, semantic
endpoint label placement and measured line breaks. The packed browser smoke
checks the compact, ranking, width and State controls across both formats.

### Common graph preparation and heading clearance

The explicit built-in adapter now prepares every PlantUML Component graph
with standard Layered placement and stable source ordering. Compounds grow
from their contents with 15 px side and bottom padding and top padding of
15 px plus the greater of 25 px and the measured heading height. A width
deficit triggers a retry that reserves the missing title space. The request
uses measured card and relationship geometry, including the reference
adapter's 1 px relationship-label margin. Single-target side notes enter the
ranked request with measured bodies and attachment links. The adapter checks
their sides and can reposition a note and its leader against the placed graph.
An authored axis and spacing, fixed ports, ranking-only edges and semantic
attachments remain in force. In note-only graphs without an authored
orientation, compatible note sides can guide the axis.

The initial implementation tried a per-relation shortcut through the
clearance margin of a heading after obstacle routing. The table records the
results of that implementation. The heading policy was subsequently aligned
with Java as described below.

| Case | diagrs SVG at `4220112` → updated | Verified behavior |
|---|---:|---|
| Spring Boot | 1515×1624 → 1809×1557 | All four notes retain their sides and targets. “Sends notifications” goes from two bends to zero and the payment route from six to two. The heading pass removes two further bends from the DTO route. The repository route retains six visible bends. The 36 shafts have 100 bends and 20 proper crossings, compared with 108 bends and 15 crossings at baseline. |
| Enterprise | 7545×3134 → 7545×3134 | The common request includes the four notes. Shaft clearance triggers compatibility recovery and both final export hashes match. The engines still differ on identical captured Java input. |
| #001, #002, #023 | 2410×374 → 2410×374, 440×655 → 446×649, 1008×573 → 1016×567 | #001 retains the authored horizontal orientation and both export hashes. Both #002 rank pairs and all five #023 layers still match the Java ranks. #002 retains 19 bends and zero proper crossings. |
| #098 | 713×534 → 721×544 | Seven single-line defaults and the seven authored width-60 wrap counts match Java. The default retains 12 bends, no proper crossings and a readable heading beside the badge. |
| Explicit ports | 586×479 → 586×479 | Common preparation reaches clearance recovery. The final images retain their port attachments and match both baseline hashes. |

The Spring Boot comparison uses pinned PlantUML 1.2026.2 and the same input
bytes for each renderer. Natural sizing reduced the raw request height
independently of ordering. Default order and seed then changed the fan-out.
Replaying Java's larger card and label measurements did not improve the
targeted routes, so placement retains the presentation's own font and glyph
metrics. The Java export has a 2073×1649 SVG viewport and different shaft
geometry. Java and diagrs encode six interface links at different levels in
their requests. Spring Boot renders with no recovery warning.

The evaluation compared byte-identical SVG and native PNG in all three DOT
modes across 17 inputs, and in 18 additional family and port exports.
The [adapter and pipeline tests](../../tests/pipeline-consumer/tests/plantuml_elk_fidelity.rs)
exercise large and small graphs, authored spacing and ports, hidden ranking
links, note attachments, label widths and caller engine replacement.

### Package headings and relation shafts

The explicit built-in PlantUML Component adapter preserves native shafts
through package titles and their decorations, including where crossing the
title changes the shaft's approach without reducing bends. The measured
container space, card and port clearance, glyph captions, note bodies and
relation label placement still apply. Notes and relation labels continue to
reserve the heading area. If the common placement cannot clear protected
geometry, the adapter reports the reason and uses compatibility routing.

The following observations compare with diagrs `e5c6630`. Proper crossings
count intersections in the interior of both painted shaft segments.
Bend and crossing totals exclude markers, note leaders and frame outlines.

| Case | Verified behavior |
|---|---|
| Spring Boot | Both two-bend approaches now cross the title ink and tab on entry to Data Access Layer and External Integration Layer. Java also crosses both titles, with a different repository target in Data Access Layer. Across 36 visible shafts, bends drop from 100 to 98 and proper crossings from 20 to 14. Attachment points and marker geometry match. The four notes retain their placement and leaders. SVG and native PNG viewports retain their sizes. |
| Enterprise | The same common graph now completes without the previous shaft-clearance recovery. The four notes retain their authored sides. The SVG viewport grows from 7545×3134 to 7977×3178. The 141 relation shafts have 534 bends and 605 proper crossings, compared with 546 bends and 569 crossings in the previous compatibility result. |
| Explicit ports | Shaft-clearance recovery still reports the reason. Attachments and the exact SVG and native PNG bytes match the baseline. |
| Prior controls | #001, #023 and #098 retain their previous SVG and native PNG bytes. #002 retains its ranks, multiline labels and diagnostic positions. The changed actor route clears its caption and crosses a package title. |

All 108 exports across three DOT selections and 16 exports of generic ELK
and other family controls match the baseline bytes.

The full Spring Boot shaft count includes the later dashed relations and
excludes their separately painted arrowheads. Counting all 36 shafts in the isolated
two-route prototype gives 20 to 16 crossings. Its earlier path slice gave
18 to 14. The complete patch gives 20 to 14 across the entire graph. See the
[pinned adapter audit](plantuml-elk-java-audit.md) for controlled replays
and presentation differences.

### Relation containment and note measurement

The explicit built-in Component adapter emits relations in their nearest
common ELK container and preserves insertion order there. ELK receives
the measured leaf box and reference label placeholders. Center and
endpoint IDs are independent of placeholder text. The adapter sets
`elk.edgeLabels.inline` on the edge, matching Java's request, and retains
the Layered defaults. The presenter retains its own fonts, label wrapping
and decoration geometry.

For a side note on a ranked relation, ELK receives the combined measured
envelope of the note, center label and existing leader gap. After
placement the presenter draws the measured text and note separately. A
labeled relation anchors the leader at the label, and an unlabeled
relation anchors it on the shaft. If the combined box cannot serve the
actual anchor, the adapter tries the ordinary adjacent note position.
If neither position clears neighboring geometry and shafts, it retries
common placement and lets the scene place the note. Authored unranked
relations retain scene note placement after routing.

| Paired case | Observation against `3145c5f` and Java 1.2026.2 |
|---|---|
| Nested and disconnected packages | Five relations now appear in group edge lists. The inner parallel pair keeps its order. SVG and native PNG match the previous diagrs export. |
| Fan-out and parallel relations | Seven root relations retain insertion order, with byte-identical SVG and native PNG in diagrs. |
| Relation note width | In the two-card probe, adding a right note increases the diagrs shaft from 57.60 to 85.60 px. The previous diagrs result stayed at 57.60 px. Java increases its shaft from 59.31 to 90.62 px. A Java card of 108.16×46.49 px corresponds to a diagrs card of 113.11×36.80 px. Each adapter measures its own visual geometry. |
| Four note sides | The vertical chain reserves left, right, top and bottom notes, including an unlabeled relation. In the horizontal chain, the unlabeled top note uses the ordinary adjacent position and retains its shaft-midpoint leader. Java uses vertical flow for both inputs. |
| Spring Boot and Enterprise | The revised requests contain 10 and 49 grouped relations, respectively. Both previous SVG and native PNG pairs match. |
| Crowded relation-note leader | A note reservation that would put the leader through a foreign shaft triggers recovery. The control matches the previous SVG and native PNG bytes, and the diagnostic reports the blocked leader. |
| Explicit ports and endpoint labels | The port fixture retains its attachments and compatibility recovery. The Class multiplicity-only control paints both labels in both renderers and matches both previous diagrs export bytes. Combined quantifier and role syntax requires separate Class support. |

Six captured requests were replayed with each structural or metadata
change reverted in isolation. Container ownership, leaf placeholders and
edge-level inline metadata did not change nodes, relation shafts or
label positions within 0.00001 px in these replays. The transfer records
the verified request structure. Relation-note measurement accounts for
the observed geometry change. The existing 28 Component, 108 DOT and 16
generic and other family export comparisons match `3145c5f` byte for byte.
See the [source audit](plantuml-elk-java-audit.md) for reproduction probes
and the scope of the endpoint-label behavior.

## Portable backend qualification

Both adapters run the same production DOT writer and JSON geometry decoder,
including the auxiliary pass for compound loops. The seven production inputs
in the table and holdout comparison produced byte-identical native and Rust
Graphviz SVGs and PNGs on this host. The standalone DOT probe used a different
set of inputs and found coordinate differences on two ported graphs. The
production check establishes equivalence on the tested views.

| Flat holdout | Java dot / Java ELK SVG viewport | diagrs Rust Graphviz / ELK SVG viewport | Observations |
|---|---|---|---|
| Class fork | 230×312 / 282×281 | 454×124 / 453×115 | Both diagrs engines retain the measured horizontal orientation. Java dot ranks downward. Rust Graphviz splays the branches and leaves both labels beside their respective arrows. |
| Component with a bypass | 675×105 / 278×276 | 664×99 / 664×98 | Rust Graphviz and Java dot put the handler above the direct client-to-store route. Rust Graphviz uses a shallow curve for that route, and ELK steps the route around the handler. |

## Fixed-default verification

The default renders have the same containment, explicit port anchors and
cubic connector geometry as the Rust Graphviz comparisons above. A native-size
SVG and PNG comparison showed the default and pinned Java dot put Carrier
to the right of the Class packages and Relay below Campus. ELK puts Carrier
to the left and Relay above Campus. Both diagrs engines retain the authored
hidden ordering constraints and the Component port sides. The default Class
return curve runs below the containers as in Java dot, with less clearance
between its label and the outer frame. The
Component Request label crosses the Delivery frame, and the added annotated
Class fixture has a relationship-note leader that crosses the Dispatch box.
Both text labels remain legible. The annotated Class (522 × 152 PNG) and
Object (317 × 101 PNG) use the measured horizontal orientation, while Java
dot places those samples vertically. Checkout uses the lateral actor
attachment shown in the pinned comparison. Use Case text roles and vertical
actor attachment are tracked separately.

The public [wide styled fixture](../../tests/pipeline-consumer/fixtures/classic-layout/wide-styled.puml)
still renders SVG. Its default-size PNG exceeds the 128 MiB raster limit
under Graphviz and returns an export error. The fixture rasterizes with
explicit ELK or with Graphviz at a reduced scale through the Rust export API.

The 305-input SVG replay used the previous `d4580eb` singleton results as
the baseline. The portal profile explicitly grants `macros_and_procedures`
and `bundled_libraries`.

| Profile | Full successes | Prior successes lost | Changed success SVGs | All-input ordered batches |
|---|---:|---:|---:|---:|
| Default grants | 263 / 305 | 0 | 82 | 10 / 10 |
| Portal grants | 272 / 305 | 0 | 91 | 10 / 10 |

Each ordered batch matched the sequence of exact singleton SVG bytes and the
expected aggregate exit status, including outputs recovered from failed inputs.
All nine success-only batches also matched in each profile. The remaining
singleton failure outcomes were unchanged. All 82 changed inputs under
default grants and 91 under portal grants also produced decodable native-size
PNGs. The corpus stays private.

The packed Chromium consumer checks byte parity with the native default for
SVG and PNG on the nested cyclic Class, ported Component and annotated Class
fixtures. It also checks the fixed default across the five families, authored
ELK and a one-call override, layout diagnostics, and the wide PNG export limit.

## Dependency and distribution

The adapter pins [graphviz-pure 1.2.0](https://crates.io/crates/graphviz-pure/1.2.0)
at upstream commit [`234fc35f116b`](https://github.com/graphviz-pure/graphviz-pure/tree/234fc35f116bceca2c34579879a6e6893112ccf8),
a Rust port of Graphviz 16.1.0. Cargo resolves six Graphviz crates at 1.2.0
and shares the existing `libm` 0.2.16. Layout requests use dot and JSON.
The adapter uses the existing diagrs SVG and PNG exporters. The six compiled
Graphviz release libraries total 18.8 MB for Apple Silicon and 17.7 MB for
`wasm32-unknown-unknown` before linking.

The Graphviz port is EPL-2.0. Core and geometry include MIT code from CORE-MATH
and Expat. Both distributions include the pinned crate notices and licenses,
including the nested MIT texts and links to the corresponding source crates.
The native archive puts these files under `share/diagrs/licenses`. The browser
tarball uses `licenses`.

| Release artifact | Base | With portable backend |
|---|---:|---:|
| Apple Silicon native executable | 26.8 MB | 32.0 MB |
| Browser WASM after wasm-bindgen | 19.7 MB | 24.2 MB |
| Packed browser tarball | 6.9 MB | 8.3 MB |

## PlantUML layout fidelity follow-up

The comparison target is Java PlantUML 1.2026.2 in conventional mode. The
public fixtures exercise composition and label clearance in SVG and PNG at
the same logical scale. Clearances, line breaks and dimensions can vary
with fonts and glyph measurements. Both diagrs Graphviz implementations
consume the same measured input. ELK continues to use its existing graph
constraints and can be selected explicitly.

| Behavior | Verified scope | Remaining limits |
|---|---|---|
| Mixed arrows and rank spacing | The [nested Class fixture](../../tests/pipeline-consumer/fixtures/classic-layout/rank-tracks.puml) exercises a flat sibling link, ordinary and longer rank steps, a reverse-facing arrow, and top-to-bottom and left-to-right orientations. The rank distance comes from shaft length or an explicit local direction. The diagram orientation sets the global axis. | Cycles, incompatible hints and cluster crossing constraints can affect the lane order. Dot satisfies rank hints where possible while minimizing crossings. |
| Disconnected classifier grid | The [classifier fixture](../../tests/pipeline-consumer/fixtures/classic-layout/classifier-islands.puml) packs disconnected sibling classifiers into rows of up to the ceiling of the square root of the group size. The layout adds invisible same-rank lane links and one-rank row links for groups of at least three. Visible links and semantic queries retain the original inventory. | The supported case is a group of isolated leaf classifiers in one scope. Packing collections of independent packages and graph components is outside this profile. |
| Orthogonal routing | The [orthogonal Component fixture](../../tests/pipeline-consumer/fixtures/classic-layout/ortho-routing.puml) uses rectangular routing, exterior relation labels and explicit port anchors on both conventional engines. The adapter keeps port corrections rectilinear and checks the exterior label positions against the placed shapes and shafts. | The label adjustment searches near the position Dot returned. Dense and conflicting layouts can still run out of clear space close to the route. |
| Actor attachments | The [Use Case fixture](../../tests/pipeline-consumer/fixtures/classic-layout/actor-caption.puml) exercises a downward shaft beginning below the actor caption and an independent lateral shaft at the pictogram in spline and orthogonal mode. | Authored lateral hints follow Dot's placement constraints. Explicit ports retain their measured side anchors. |

### Authored spacing and orthogonal link order

The conventional engines read global `skinparam nodesep` and `ranksep` line
directives as positive decimal integers in logical pixels and divide by 72
for DOT. The last directive for each setting wins. Zero, a sign, a fractional
value or other invalid text leaves the engine default in effect. Explicit
caller options take precedence independently for each axis. Measured
clearance can require additional space.

The [branch-order fixture](../../tests/pipeline-consumer/fixtures/classic-layout/ortho-branch-order.puml)
checks two ordered branch ranks, convergence, hidden links, visible arrow
orientation and measured labels. Pinned Java DOT groups links between the
same endpoint pair, including reverse arrows, at the first authored link
for that pair. The orthogonal diagrs writer applies the same grouping and
writes one-unit links before regular node declarations. Longer links follow
the declarations. A lateral direction makes a one-unit link even with a
longer shaft. In Class and Object, one short link makes its parallel links
short for orthogonal DOT ranking as well. Visibility does not determine the
phase. The measured graph
retains its semantic order and association IDs.

On Graphviz 14.1.5, native and bundled Rust DOT produced identical SVG and
PNG for the layered comparison, branch-order fixture, port fixture and a
mixed-direction control with a group, visible and hidden parallel links
and an explicit port. Orthogonal labels keep their measured text and use
nearby clear space when the original position is obstructed. Dense routes
can still leave a long label offset from its shaft. Compound and typed spline
controls, plus the layered diagram explicitly rendered with ELK, retained
their starting SVG and PNG bytes.

A 305-input replay from `063212c` retained 287 default, 302 portal, and 303
C4 successes with unchanged singleton exit statuses. Each profile's ten
ordered chunks and full batch matched its singleton SVG stream and aggregate
status. The four changed diagrams kept their ordered text and glyphs and
their version 2 syntax and semantic inspection output.

To capture the oracle's measured DOT, run each fixture separately in the
directory where you want Java to write `svek.dot` and `svek.svg`.

```sh
java -Djava.awt.headless=true -jar "$plantuml_jar" -debugsvek -tsvg -nometadata "$fixture"
java -Djava.awt.headless=true -jar "$plantuml_jar" -tpng -nometadata "$fixture"
```

The expected visual changes include closer sibling ranks for short links,
larger gaps for longer shafts, packed classifier grids, orthogonal bends,
and caption clearance on downward actor departures. The three-profile
replay checks that each previously rendered diagram is still rendered and
that complete and chunked batches match their single-diagram outputs in
order. Explicit ELK holdouts check SVG and PNG byte parity against the
previous revision.

## Verification

Run from the repository root. The ignored tests require the native Graphviz
runtime. The other tests exercise portable placement, cubic painting, export limits
and override precedence.

```sh
CARGO_INCREMENTAL=0 cargo test -p pipeline-consumer --features classic-layout \
  --test plantuml_classic_layout -- --include-ignored
openspec validate add-plantuml-classic-layout --strict --no-interactive
```

Set `plantuml_jar` to the JAR from the pinned baseline harness and
`layout_output` to an existing output directory. These commands use the
same fixture for both reference SVGs.

```sh
fixture=tests/pipeline-consumer/fixtures/classic-layout/classes.puml
java -Djava.awt.headless=true -jar "$plantuml_jar" -pipe -tsvg < "$fixture" > "$layout_output/classes-dot.svg"
awk 'NR == 2 { print "!pragma layout elk" } { print }' "$fixture" | \
  java -Djava.awt.headless=true -jar "$plantuml_jar" -pipe -tsvg > "$layout_output/classes-elk.svg"
```

The native and Rust tests check containment, explicit ports, endpoint
identity and exporters against ELK on shared views. It compares SVG cubic commands and PNG ink for a
curved Class return leg and verifies the arrowhead against the endpoint
tangent. On macOS the native CLI also returned layout diagnostics for an
absent library, an empty plugin directory and a plugin configuration without
the JSON output device. Earlier adapter qualification also confirmed that portable rendering worked with
the system Graphviz library missing.
