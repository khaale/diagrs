# BPMN XML support

BPMN 2.0 XML analysis is available through the optional Rust frontend
`diagrs-bpmn` and the notation-independent family `diagrs-process`. The same
XML vocabulary can appear in either a `.bpmn` or `.xml` file. Kroki accepts
the XML as the source of a `POST /bpmn/svg` request and passes it to the
bpmn-js viewer. The larger Kroki gallery example includes constructs outside
the first analysis slice, including lanes and collaboration.
[Kroki gallery](https://kroki.io/examples.html#bpmn) ·
[Pinned conversion code](https://github.com/yuzutech/kroki/blob/6ff217b8be329f50d6952c8c49da6285f8c511a0/bpmn/src/worker.js) ·
[OMG BPMN 2.0.2 and XML schemas](https://www.omg.org/spec/BPMN/2.0.2/)

| Input or behavior | Status | Exercised evidence |
|---|---|---|
| Process elements and sequence flows | Supported subset | [Modeler export](../../tests/bpmn-consumer/fixtures/branching.bpmn) contains a start event, task, exclusive gateway, two end events and directed sequence flows. The Rust consumer checks authored IDs, names, containment, flow endpoints, forward references and UTF-8 declaration ranges. |
| BPMN Diagram Interchange (BPMN DI) | Analysis supported | The consumer checks plane and occurrence IDs, references to semantic IDs, shape and label bounds, gateway marker flag, waypoint order and declaration ranges. [Two views](../../tests/bpmn-consumer/fixtures/branching-two-planes.bpmn) preserve distinct authored occurrences in document order. |
| Analysis with no DI | Supported | The [DI-free counterpart](../../tests/bpmn-consumer/fixtures/branching-no-di.bpmn) has the same portable process payload and supplies no authored view. |
| Namespace-aware parsing and recovery | Supported subset | [Substituted prefixes](../../tests/bpmn-consumer/fixtures/branching-prefixes.bpmn) and a default model namespace preserve process facts. An alternate local QName prefix resolves through `targetNamespace`. Both AST and facts retain UTF-8 byte ranges. The [dangling target](../../tests/bpmn-consumer/fixtures/branching-dangling.bpmn) produces a diagnostic on the reference value and preserves the valid graph and DI. |
| Portable inspection | Supported in v2 | The separate Rust consumer registers both crates and validates the envelope, source ranges and family and frontend payload schemas. A separately built process model uses the same family projection. |
| Authored-plane rendering | Supported | The public Rust pipeline renders start and end events, tasks, an exclusive gateway and directed sequence flows to SVG and PNG. The [branching comparison](examples/bpmn-branching.md) uses the unchanged modeler export. |
| Select a view | Supported | The first plane is the default. Select a diagram or plane by ID, including the [alternate view](examples/bpmn-branching-two-planes.md). An unknown ID reports the available IDs. |
| Rendering with no DI | Unsupported | Analysis still returns the process. The render request identifies the missing BPMN DI in the [no-DI comparison](examples/bpmn-branching-no-di.md). |

The supported process subset contains top-level processes with generic tasks,
start and end events, exclusive gateways and sequence flows. References are
resolved within the document, and flows and DI occurrences are checked against
their process. Authored `incoming` and `outgoing` references are checked
against the corresponding sequence flow endpoints. Collaboration, lanes,
subprocesses, other task and gateway kinds, event definitions, expression
evaluation and vendor extensions are outside this slice. Unsupported elements
remain in the syntax view and produce located diagnostics. Attributes beyond
the supported subset remain available in the syntax view. The frontend
disables DTDs and performs no file or network resolution. Malformed XML is a
document diagnostic. Invalid references and geometry leave the remaining
model and authored view available.
Validation covers the supported subset. Full BPMN XSD validation and automatic
layout are outside this slice.

[Fixture provenance and expected facts](../../tests/bpmn-consumer/fixtures/README.md) ·
[Independent Rust checks](../../tests/bpmn-consumer/tests/analysis.rs) ·
[BPMN XML analysis change](../../openspec/changes/archive/2026-12-02-analyze-bpmn-xml/proposal.md)

## Rust composition

With path dependencies on `diagrs-bpmn`, `diagrs-process` and `diagrs`
with `default-features = false`:

```rust
use diagrs::{Application, SourceFile};
use diagrs_bpmn::{Bpmn, NOTATION};
use diagrs_process::{view::AuthoredPlanes, ProcessFamily};

let mut app = Application::new();
app.register_frontend(NOTATION, Bpmn);
app.register_family::<ProcessFamily>().unwrap();

let source = SourceFile::new("example.bpmn", xml);
let (blocks, diagnostics) = app.analyze_recovering(NOTATION, &source).unwrap();
for block in &blocks {
    let model = block.model::<ProcessFamily>().unwrap();
    let first_plane = AuthoredPlanes::from_block(block).and_then(AuthoredPlanes::first);
    // Inspect the model, optional view, and block diagnostics.
}
```

The `bpmn-consumer` package demonstrates this registration. From the workspace
root, `cargo test -p bpmn-consumer` checks the matrix and
`cargo tree -p bpmn-consumer --edges normal` shows the analysis dependency
graph with no PlantUML, graphics, layout or exporter crates.

## Authored rendering evidence

The [unified gallery](examples/index.html#bpmn-branching) compares diagrs with
[bpmn-js 18.31.1](examples/bpmn-js-previews.json) at the same scale within each
pair. Use **Print / Save PDF** for the A3 landscape layout. The default and
alternate planes keep their shape bounds and three-point Yes and No routes.
The alternate keeps its wider spacing, fractional positions and negative
coordinates, with a common canvas translation. Both renderers show the gateway
X and the authored French labels, including `Oui` and `Non`. Diagrs uses
embedded Golos Text glyph outlines in the gallery. The viewer uses Arial
with a browser font fallback. Stroke weights, arrowheads, label baselines
and outer margins vary between the two renderers. bpmn-js rounds route
turns, while diagrs draws straight segments through the waypoints. The
lower route crosses the authored gateway label area in both previews.

To compose the public Rust API, enable the facade's `process-render` feature
and the desired `svg` or `png` exporter. Register `diagrs_bpmn::Bpmn` and
`diagrs::process_pipeline(font)` on an `Application`. Call `render` for the
first authored plane or `render_view` with a diagram or plane ID. Scene
occurrence IDs resolve to the selected plane's ordered DI entries and semantic
origins through `ProcessView`. The [public consumer checks](../../tests/bpmn-consumer/tests/render.rs)
verify both formats, including decoded PNG pixels, occurrence IDs, source
ranges, label bounds, routes and view diagnostics.

The [analysis consumer](../../tests/bpmn-consumer/tests/analysis.rs) also runs
without renderer features. Automatic layout, execution semantics and vendor
extensions are outside this slice.
