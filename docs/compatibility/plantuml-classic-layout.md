# PlantUML structural layout engines

ELK is the default for native applications, the browser package and the Rust
facade. The native applications configure an opt-in `graphviz` engine for
Component and the shared structural family, Class, Object, Use Case and
Deployment. State continues to use its existing ELK pipeline. Sequence,
Activity, Timing, Files and structured data use their family engines.

| Host | ELK | Optional Graphviz |
|---|---|---|
| macOS native | Default, bundled Rust implementation | Verified on Apple Silicon with Homebrew Graphviz 14.1.5 and its matching plugins |
| Linux native | Default, bundled Rust implementation | Runtime loader enabled, requires Graphviz 13+ and matching plugins. Runtime geometry is verified on macOS |
| Windows native and browser WASM | Default, bundled Rust implementation | Unregistered |
| Rust library | Default when structural rendering is enabled | Enable the `graphviz` Cargo feature on macOS or Linux, or register `diagrs::graphviz::Graphviz` in a compatible pipeline |

Use `diagrs render --notation plantuml --layout graphviz --format svg input.puml`
to select Graphviz for one native call. An authored `!pragma layout graphviz` also
works in the native PlantUML compatibility command. The order is one-call
override, authored pragma, application default and library default. An authored
`!pragma layout elk` selects ELK even if the application sets a different
default. An unavailable request fails with the family and requested engine.
Source requests link diagnostics to the pragma. [Engine selection](../architecture.md#layout-and-output)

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

The conventional candidate is closer to the Java conventional viewport for
Class and Deployment. It still has frame and projected-port clearance
limitations, and requires matching runtime libraries and plugins from the
host. Those costs rule out a default switch for this change. Native Graphviz
bundling and browser packaging are deferred. On the private default-grant
replay, 239 of 305 cases rendered, all 239 previous successes were retained
with byte-identical SVGs, and all eight ordered batches matched singleton
output.

## Verification

Run from the repository root. The native integration test requires the
Graphviz runtime. The other tests exercise the measured fixture inputs and
ELK selection independently of the runtime.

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

The native test checks both adapters' containment, explicit ports, endpoint
identity and exporters. It compares SVG cubic commands and PNG ink for a
curved Class return leg and verifies the arrowhead against the endpoint
tangent. On macOS the native CLI also returned layout diagnostics for an
absent library, an empty plugin directory and a plugin configuration without
the JSON output device. With the library missing, the ordinary ELK render
matched the baseline SVG.
