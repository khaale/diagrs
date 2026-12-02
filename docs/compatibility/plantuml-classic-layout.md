# PlantUML structural layout engines

The native CLI, PlantUML compatibility CLI and browser package use
`graphviz-rust` automatically for qualified simple PlantUML graphs in Component,
Class, Object, Use Case and Deployment. Other graphs in those families use ELK.
State uses ELK. Sequence, Activity, Timing, Files and structured data use
their family engines.

| Host | `graphviz-rust` | `graphviz` |
|---|---|---|
| macOS native | Bundled, built and run on Apple Silicon | Explicit. Verified on Apple Silicon with Graphviz 14.1.5 and matching plugins |
| Linux native | Bundled in the CLI build configuration | Explicit. Requires Graphviz 13+ and matching plugins |
| Windows native | Bundled in the CLI build configuration | Unavailable |
| Browser WASM | Bundled, built for `wasm32-unknown-unknown` | Unavailable |
| Rust library | Enable `graphviz-rust` with the built-in structural pipelines. The `plantuml` feature enables automatic selection for its blocks | Enable `graphviz` on macOS and Linux, or register `diagrs::graphviz::Graphviz` in a compatible pipeline |

The automatic profile requires a complete PlantUML block with 2–12 top-level
nodes and 1–16 visible relations. It supports ordinary node and relation
labels up to 2,048 logical pixels in either dimension and the measured graph
orientation. Graphs with nesting, explicit ports, external glyphs, annotations,
endpoint labels, self-loops, hidden or unranked relations, or per-edge
direction constraints go directly to ELK. The candidate must return finite
node bounds and a viewport of at most 8,388,608 logical pixels after rounding
dimensions up. This leaves room for 2× PNG exports. The placement must include
the expected identities, node and edge labels, and cubic and sampled routes.
The routes must attach to their semantic nodes and advance on the measured rank axis.
That check sends cycles and incomplete geometry to ELK. The prepared result
reports the selected engine and includes a warning if an attempted candidate
fails.

Use `diagrs render --notation plantuml --layout graphviz-rust --format svg input.puml`
to select the portable engine for one call. An authored
`!pragma layout graphviz-rust` also works. Use `graphviz` for the native comparison
or `elk` to select ELK. Selection follows one-call override, authored pragma,
application default and automatic library policy. An explicit request reports
its own failure with the family and requested engine. Source requests link
diagnostics to the pragma. [Engine selection](../architecture.md#layout-and-output)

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

The expected automatic visual changes are smooth cubic shafts, different label
positions, and small changes in spacing and viewport size on eligible graphs.
Checkout and nested, ported and constrained fixtures retain automatic ELK.
Explicit Graphviz on Checkout approaches the actor laterally and leaves the
caption clear. Use Case text-role alignment and the vertical actor attachment
are tracked separately.

The default-grant replay at base `236fce6` retained all 257 of 305 prior
successes with byte-identical SVGs. All nine ordered batches matched the
257 singleton SVGs. The two public flat holdouts exercise the default switch.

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

## Verification

Run from the repository root. The ignored tests require the native Graphviz
runtime. The other tests exercise portable placement, cubic painting, fallback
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
the JSON output device. With the library missing, the ordinary ELK render
matched the baseline SVG.
