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
| SVG and PNG output | Planned | [Authored-plane rendering](../../openspec/changes/render-bpmn-di/proposal.md) owns comparison with the pinned bpmn-js viewer and visual evidence. |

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
[BPMN XML analysis change](../../openspec/changes/analyze-bpmn-xml/proposal.md)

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
