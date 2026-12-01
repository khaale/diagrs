# Diagram library architecture

**Design draft.** PlantUML is the first input language. The compatibility target is to accept existing documents unchanged and preserve the meaning of their constructs. The layout engine may choose different coordinates. Java PlantUML 1.2026.2 is the current comparison baseline. The first release's target version and supported families remain open.

## Representations and consumers

| Representation | Data it owns | Consumers |
|---|---|---|
| Source document | Original files, byte ranges, diagram boundaries, comments, preprocessor directives and macro bodies. A macro body can contain a fragment of a future command. | Source analysis, editor tooling, preprocessor |
| Expanded input | Expanded text and a source map. An expansion can have multiple origins, including the invocation, definition and include chain. | Family parser, diagnostics |
| Notation AST | Typed commands, arguments, arrow syntax, explicit blocks, style rules and spans in the expanded input. An unrecognized command retains its source and a diagnostic. | Dialect validators, visitors, semantic analysis |
| Semantic model | Structural diagrams have elements, containment, ports and typed relations with resolved endpoints. Sequence diagrams have participants, ordered events, branches, parallel messages and activations. | Queries, semantic validation, view construction |
| View | Instances of model elements, visible labels, presentation groups, computed styles and layout constraints. A typical PlantUML diagram produces one implicit view. | Text measurement, layout preparation |
| Placed view and scene | The placed view owns bounds, port and label positions and edge routes. The scene adds draw order, paths, shapes, text and references back to view objects. | SVG export, PNG rasterization, hit testing |

Each notation exposes its own AST. Notations that express the same diagram family can share a semantic model. Each stage is independently callable so an application can inspect a document or query its model without loading fonts or running layout.

### Following a reference through the pipeline

Suppose a procedure in an included file declares a component with alias `API` in package `Sales/Internal`. The main file contains `API --> Q`. An editor can select the procedure invocation in the source document. The expanded AST contains the declaration and the alias token in the arrow. The model contains an edge between two resolved elements and the explicit parent chain from the component to `Internal` to `Sales`. A tool can navigate from the edge to its line and from the generated component to its invocation and definition.

A model element and its occurrence in a view have separate identities. The same component can appear in several views with different positions. A hidden directional edge remains available to a dialect-aware validator and contributes an ordering hint in the view. Its stroke can be omitted from the scene. The LikeC4 model and view implementation is a reference for this boundary.

### Layout and output

The graph engine takes a containment tree, relations crossing that tree, ports, measured labels and constraints. The sequence engine takes ordered participants, events, activations and fragments. Both use the same text measurement service and return geometry to the scene builder.

A constraint carries its scope, strength and origin. An unsatisfied requirement produces a diagnostic. The engine can return a placed view with a warning for an unmet preference. The PlantUML adapter assigns strength according to the particular construct. Font changes require remeasurement and layout. A fill color change only affects painting.

The proposed first export path is Scene → SVG → PNG rasterization. Rust modules provide the initial extension points for frontends, layout engines and exporters. The public serialization format and external plugin protocol can be decided once two diagram families exercise the contracts.

## Compatibility fixtures

Each case records its upstream origin and revision, Java version, unchanged input files including relative includes, expected Java outcome and the semantic assertions under test. Multi-diagram sources need expectations per block. Prefer small assertions that survive changes to internal representations.

| Fixture group | Example assertion |
|---|---|
| Preprocessing | A local include and procedure invocation declare exactly one component with the requested alias. Diagnostics identify the correct file. Cover nested includes, conditional branches and the C4 standard library separately. |
| Structural diagrams | A port belongs to the expected component and has the correct kind. A dependency crosses the expected package boundaries. A hidden edge retains its direction and its style remains available to analysis. |
| Sequence diagrams | Messages stay in their branch, parallel messages retain their relationship and activations have the expected endpoints. Use upstream Teoz and arrow examples. |
| Invalid or unsupported input | A Java syntax error, a valid construct the implementation cannot interpret, and a partial editor result have distinguishable outcomes. A dropped command prevents a full-success result. |
| Layout and output | A port lies on its container boundary, its edge terminates at the port, and required constraints hold. SVG and PNG share line breaks. |

Java syntax checking gives an acceptance result and family classification. Establish semantic expectations independently using the upstream test, a Java API, a structured export available for that family, or manual annotation of a minimal example. Candidate AST dumps help explain differences. Geometry tests assert invariants rather than matching pixel snapshots.

## Open decisions

1. Choose the supported PlantUML release and define how to report constructs added later. Track coverage by family and construct.
2. Agree on the first public queries. Candidates are locating an edge in source, enumerating dependencies across a package boundary, and listing messages in a sequence branch.
3. Define partial parse results for editors and the strict validation outcome when a construct is lost.
4. Choose reusable frontend components against these queries. The initial evaluation already exposes different gaps in the two Rust candidates. [Reference audit](reference-audit.md)
