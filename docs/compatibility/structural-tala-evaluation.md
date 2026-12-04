# Experimental TALA placement and routing

The `evaluate-structural-tala` experiment ran the pinned `d2-rs-tala` engine
through the structural presenter and SVG/PNG exporters at diagrs base
`6dcd46e`. Full TALA produced a plausible two-dimensional layout for the
nested control and a less horizontal Enterprise layout. TALA routing over ELK
simplified the nested control while keeping its node geometry. On both private
architecture diagrams it traded fewer turns for more crossings than PlantUML ELK.
Neither result justifies promoting TALA to a built-in engine.

## Comparison

Every variant received the same measured Component graph for each fixture,
including the explicit PlantUML ELK edge-label width and the production Golos
Text font. Rust DOT uses the ordinary built-in Rust adapter with those matched
measurements. The harness independently calls `Application::prepare` with
`elk` and checks SVG bytes against the matched-graph ELK run. All five matched.
The fresh Spring Boot and Enterprise ELK SVG and PNG also matched the earlier
`elk-heading-final` and `elk-adapter-rules` exports byte for byte.

| Fixture | Nodes (ports) / visible routes / main relation labels | Authored annotations |
|---|---:|---:|
| Layered | 6 / 6 / 6 | 0 |
| Nested | 10 / 6 / 6 | 1 |
| Anchor | 4 (2) / 1 / 1 | 0 |
| Spring Boot | 37 / 36 / 30 | 5 |
| Enterprise | 143 / 141 / 0 | 5 |

| Fixture | Variant | Canvas, px | Turns | Crossings | Assessment |
|---|---|---:|---:|---:|---|
| Layered | PlantUML ELK | 732 × 119 | 4 | 0 | Compact left-to-right ranks and two legible branches. |
| | Rust DOT | 738 × 124 | 0 | 0 | Shortest total route length in this control. The smooth branches read clearly. |
| | Full TALA | 936 × 125 | 8 | 0 | Preserves left-to-right flow. The wider lanes and extra turns buy little here. |
| | ELK + TALA routing | 736 × 128 | 6 | 0 | Keeps the ranks and branches. The extra turns and routing time add little value. |
| Nested | PlantUML ELK | 546 × 753 | 10 | 0 | Narrow arrangement. The return route skirts the left group along a long path. |
| | Rust DOT | 728 × 450 | 2 | 0 | Shortest route length of the four. The wide outer arc around the left group adds visual weight. |
| | Full TALA | 903 × 530 | 1 | 0 | Side-by-side groups communicate the two-way flow clearly. One cross-group shaft crosses the long heading and the note falls below its target. |
| | ELK + TALA routing | 568 × 753 | 3 | 0 | Most promising routing-only example. It shortens the return path, keeps the right-side note and crosses two measured text bands, down from four. |
| Anchor | PlantUML ELK | 411 × 308 | 2 | 0 | Reaches both exact port anchors after the production compatibility-routing recovery. |
| | Rust DOT | 292 × 349 | 2 | 0 | Reaches both exact port anchors. Two measured node label bands intersect the route. |
| | Full TALA | — | — | — | Exact port attachment is unsupported. |
| | ELK + TALA routing | — | — | — | Exact port attachment is unsupported. No rerouted image was produced. |
| Spring Boot | PlantUML ELK | 1,809 × 1,557 | 98 | 14 | Lowest crossing count and the clearest separation between the groups. Several long shafts follow outer corridors. |
| | Rust DOT | 2,006 × 1,048 | 22 | 30 | Broadest and shallowest. Curves shorten the routes, with denser intersections between the central groups. |
| | Full TALA | 1,431 × 1,863 | 27 | 38 | Narrower and taller, with a different group order and legible note blocks. Crossings in the central area make the flow harder to trace. |
| | ELK + TALA routing | 1,809 × 1,559 | 38 | 26 | Preserves ELK's groups and most of its canvas. One relation label is crossed by another shaft. |
| Enterprise | PlantUML ELK | 7,977 × 3,178 | 534 | 605 | Easier to trace than DOT or the hybrid in the dense middle. Long orthogonal channels dominate the canvas. |
| | Rust DOT | 10,849 × 1,514 | 103 | 1,048 | Fastest placement. The wide ribbon of intersecting splines is hard to follow. |
| | Full TALA | 6,095 × 5,045 | 242 | 555 | Shortest total route length and fewest counted crossings. The more even aspect ratio helps navigation, but the canvas is taller and larger in area than ELK's. |
| | ELK + TALA routing | 8,038 × 3,224 | 180 | 734 | Fewer turns and shorter runs than ELK. Extra crossings between the same groups offset the simplification. |

Canvas shows the actual export size rounded to the nearest pixel. Measurements
use the placed routes before painting. Turns are vertices with a heading
change greater than 15°. The same calculation runs over sampled cubic
subpaths and polylines. A smooth curve can therefore register few turns.
Crossings are proper interior intersections between segments on different
edges. Shared vertices, collinear overlap, self-intersections and intersections
exactly at a sampling vertex are outside the count. Label checks use measured
text rectangles and route segments. The shared presenter may adjust shape
attachment, note leaders and some label origins, so the SVG and PNG support
the readability judgments.

## Geometry and constraints

- All 18 successful fixture/variant combinations retained node IDs, parent
  IDs, port inventory, visible route IDs and measured main label inventory.
  Every child rectangle remained within its parent rectangle. The TALA modes
  produced no relation label-pair overlaps on the four supported fixtures.
  The anchor control produced two explicit unsupported outcomes.
- The routing-only adapter passed ELK's root-frame rectangles and parent
  links to `Engine::route_edges`. It compared each returned x, y, width and
  height with the ELK input before importing any edge geometry. Maximum
  absolute delta was **0 px**, with exact equality on 6, 10, 37 and 143
  rectangles respectively in all three calls per supported fixture. The
  adapter retained ELK's node label bands and engine-placed note geometry.
  The export may expand and translate the whole drawing to show new geometry.
- TALA full layout uses seed `1` and concurrency `1`. Its node boxes and
  relation routes come from `Engine::layout`. The prototype positions the
  existing ordered diagrs node label bands, reserves container headers and
  maps measured circular interfaces. Foreign node shapes mostly use their
  rectangular envelopes. Both modes use the reference's route-label
  position math with TALA's position and percentage.
- Both TALA paths reject a visible exact port or row anchor or a required
  edge side. Full TALA also rejects authored ports without relations. The
  adapter reports unmodeled hints including edge-specific directions, DOT
  tracks, hidden ranking edges and compound terminal preferences where
  present. The layered control exercises global flow direction. Authored
  relative ordering remains unqualified. TALA does not route around PlantUML
  title tabs or notes as dedicated obstacles. The shared presenter still
  paints the notes.
  Neither TALA variant substitutes routes when the engine fails.

## Layout cost

Wall time in milliseconds on arm64 macOS 27.2.1, Rust 1.99.0, Cargo's
optimized dev profile. These are medians of three consecutive calls on the
same measurement. Ranges are shown in parentheses. The timer includes
adapter translation and layout, with parsing, measurement, metrics, painting
and export outside the timer. The hybrid column measures the incremental
routing call over an already placed ELK graph. Add the ELK call for a fresh
layout. This sample measures the prototype on one host.

| Fixture | PlantUML ELK | Rust DOT | Full TALA | ELK + TALA routing increment |
|---|---:|---:|---:|---:|
| Layered | 0.88 (0.65–0.91) | 0.57 (0.50–2.87) | 11.03 (10.62–18.08) | 2.04 (1.89–2.52) |
| Nested | 3.00 (2.96–3.27) | 0.94 (0.84–1.31) | 21.19 (20.67–23.30) | 3.08 (2.96–3.28) |
| Anchor | 1.38 (1.32–1.49) | 0.47 (0.40–0.67) | Unsupported | Unsupported |
| Spring Boot | 7.32 (7.24–7.89) | 4.85 (4.68–4.97) | 380.82 (370.92–392.35) | 42.41 (41.23–49.29) |
| Enterprise | 35.18 (32.11–35.69) | 14.03 (13.18–14.06) | 8,749.33 (7,042.29–8,964.93) | 1,045.26 (750.44–1,102.79) |

All three calls per successful engine and fixture returned identical measured
geometry in this run. Both TALA variants rejected the anchor control on all
three attempts. Full TALA on Enterprise took about 8.7 seconds at the median,
which confines the observed visual improvement to asynchronous or offline use.

## Native and WASM reproduction

The [harness](../../openspec/changes/evaluate-structural-tala/harness/) creates
an isolated Cargo package outside the checkout. Its own lockfile pins resolved
dependencies. The script checks the reference at
`3d5c615d23b8b567373c6f9fedc28df4adac03c8`. Supply that checkout via
`TALA_REFERENCE` if it is outside `references/d2-rs`. Its manifest requires
Rust 1.98.1. The harness uses Cargo `+1.99.0` independently of the reference's
1.100.0 toolchain file, with optimizations at level 1, debug info off and
incremental compilation off.

```sh
harness=openspec/changes/evaluate-structural-tala/harness
scratch=$(mktemp -d)
"$harness/run.sh" native "$scratch"
# Add these positional arguments for the private fixtures, if available.
"$harness/run.sh" native "$scratch" /path/to/spring.puml /path/to/enterprise.puml
# Optional external comparison images named <fixture>.svg.
python3 "$harness/gallery.py" "$scratch/gallery" --baseline /path/to/baselines
```

Open `gallery/index.html` in the scratch directory. The scale slider applies
one logical pixel scale to all diagrams. The gallery links to full-size SVGs,
PNGs and metrics. The harness saves raw occurrence geometry in `runs.json`.
Keep these generated files and the two private input diagrams in local storage.
The Spring Boot fixture uses the bundled-library grant for its theme.

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.99.0
# Install the CLI first if wasm-bindgen 0.2.130 is unavailable.
cargo install --locked wasm-bindgen-cli --version 0.2.130
"$harness/run.sh" wasm "$scratch"
python3 -m http.server --directory "$scratch/browser" 8000
```

The WASM script builds the experimental package for
`wasm32-unknown-unknown`, generates web bindings and exercises the module
under Node. The recorded check passed in Node 24.20.0 and in Google Chrome
with the served `index.html`. The uncompressed development WASM file was
approximately 42 MiB.
The check analyzes the layered and nested controls, runs both TALA modes
including ELK placement for the hybrid, verifies output inventory and frozen
bounds, and exports SVG. The experiment leaves production WASM package size,
large browser inputs, UI responsiveness, worker integration and PNG in WASM
unqualified. The host checks use purpose-built experimental bindings.

Current-engine controls passed with 31 classic-layout tests and 12 ELK
fidelity tests. Five native Graphviz tests were ignored. Strict OpenSpec
validation passed.

```sh
cargo test --locked -p pipeline-consumer --features render,classic-layout \
  --test plantuml_elk_fidelity --test plantuml_classic_layout
openspec validate evaluate-structural-tala --strict --no-interactive
```
