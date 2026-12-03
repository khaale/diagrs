# PlantUML State layout

PlantUML State uses `graphviz-rust` by default when bundled. The native
`graphviz` engine is available explicitly on macOS and Linux with a
[compatible Graphviz installation](plantuml-classic-layout.md). A build
without the portable engine defaults to ELK. A render option takes precedence
over `!pragma layout`, then the application default and library default.
The selected engine supplies either the placement or an error.

The comparison used pinned Java PlantUML 1.2026.2 with native DOT, the
starting diagrs ELK pipeline, and both diagrs Graphviz engines. Java's DOT
trace for the nested control shows a separate graph per scope, with labeled
ranked transitions and a self-edge. Diagrs uses a measured graph with DOT
clusters and routes compound self-loops in an auxiliary pass. For forward transitions between a compound and
an external state, its internal initial and final occurrences guide routing
when present. The visible shaft still attaches to the compound boundary. State
glyphs, semantic endpoints, guards, actions and note targets stay with their
original occurrences.

| Comparison | Observation at unit scale in SVG and native PNG |
|---|---|
| Branching State cohort | DOT follows the reference branch and return structure more closely. The default flow stays top-to-bottom when a local leftward hint calls for a lateral branch. Measured labels reserve space in DOT. A clearance check keeps labels beside the routes where space permits. |
| [Nested initial/final and guarded self-loop](../../tests/pipeline-consumer/fixtures/classic-layout/state-nested.puml) | DOT preserves each enclosing frame and separates the loop from the incoming and outgoing arrows. Each entry and exit in the vertical flow meets the appropriate frame edge or terminal. The self-loop follows the reference's exposed side curve. |
| [Left-to-right flow with a local direction](../../tests/pipeline-consumer/fixtures/classic-layout/state-sideways.puml) | The horizontal flow steps down at the authored local hint. The reference does the same. The isolated left-facing and reverse-spelled controls also preserve source and target. An unhinted reverse arrow stays lateral regardless of shaft length. |
| [Parallel compound transitions](../../tests/pipeline-consumer/fixtures/classic-layout/state-parallel.puml) | Two transition labels stay between the compounds beside their own shafts. The clearance pass reserves each compound heading across the frame width. |
| Notes on a state and a transition | The shared presenter keeps node-side attachment, anchors a note to its transition label when present and uses the route when the transition is unlabeled. Dense note groups can move a note away from its anchor or bring a leader close to another note. Java uses different note shapes and leader placement. |

The default follows the observed branch composition, separation of loop
routes and preservation of directional hints. Cases with conflicting hints
can still produce a preference warning. A short explicitly vertical hint
keeps its established diagrs preference and can use a rank step where Java
puts the endpoints on a shared rank. A cycle through a compound can
place the initial marker beside the compound. With orthogonal routing,
transition labels can overlap frame strokes when the bounded clearance
search finds no clear position near the route. Cluster sizes,
typography, wrapping, routing curvature and attachment spacing can differ
from Java. Cross-scope syntax, concurrent regions and additional State
pseudostates remain outside the [State input scope](plantuml.md#behavioral-uml-scope).

Verification covers both Graphviz engines via the public compound layout
consumer tests. The same suite exercises explicit ELK, per-call override,
occurrence identity, route attachment, label clearance, and failure
propagation. The original State syntax and typed analysis fixtures also run
under the selected default.

Replay preserved 286/305 default, 301/305 portal and 302/305 C4 successes.
Only the five State SVGs changed in each profile. The ten ordered chunks
and the full batch matched the singleton SVGs and aggregate exit status.
State AST and model inspection v2, explicit ELK SVG and PNG, and the
nearby family holdouts matched the starting build.

```sh
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer --features classic-layout \
  --test plantuml_classic_layout -- --include-ignored
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer --features classic-layout \
  --test uml_render state_
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer \
  --features uml-render,render,sequence-render,activity-render \
  --test uml_render --test behavioral --test plantuml_annotations --test attached_notes
openspec validate support-plantuml-state-graphviz --strict --no-interactive
```
