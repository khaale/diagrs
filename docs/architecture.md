# Diagram library architecture

PlantUML is the first input language. The compatibility target is to accept existing documents unchanged and preserve the meaning of their constructs. The layout engine may choose different coordinates. [Java PlantUML 1.2026.2](../tests/plantuml-baseline/README.md) is the comparison baseline. The first release's target version and supported families remain open.

The [target module architecture](module-architecture.md) maps these contracts to Cargo packages, follows requests through them and defines ownership of the data passed between them. Its extension walkthroughs cover an external semantic family, replacement layout and rendering engines, and a new export format.

## Representations and consumers

| Representation | Data it owns | Consumers |
|---|---|---|
| Source document | Original files, byte ranges, diagram boundaries, comments, preprocessor directives and macro bodies. A macro body can contain a fragment of a future command. | Source analysis, editor tooling, preprocessor |
| Expanded input | Expanded text and a source map. An expansion can have multiple origins, including the invocation, definition and include chain. | Family parser, diagnostics |
| Notation AST | Typed commands, arguments, arrow syntax, explicit blocks, style rules and spans in the expanded input. An unrecognized command retains its source and a diagnostic. | Dialect validators, visitors, semantic analysis |
| Semantic model | Structural diagrams have elements, containment, ports and typed relations with resolved endpoints. Sequence diagrams have participants, ordered events, branches, parallel messages and activations. | Queries, semantic validation, view construction |
| View | Instances of model elements, visible labels, presentation groups, computed styles and layout constraints. A typical PlantUML diagram produces one implicit view. | Text measurement, layout preparation |
| Placed view and scene | The placed view owns bounds, port and label positions and edge routes. The scene adds draw order, paths, shapes, text and references back to view objects. | SVG export, PNG rasterization, hit testing |

Each notation exposes its own AST. The public semantic model is defined per diagram family and shared by frontends for that family. Each stage is independently callable so an application can inspect a document or query its model without loading fonts or running layout.

### One sequence model across notations

PlantUML's `Client -> Billing : pay` and Mermaid's `Client->>Billing: pay` express the same interaction for a participant or message query. If Mermaid support is added, both frontends will produce two participants and one message whose sender is Client, receiver is Billing and label is pay. A catalog validator can enumerate participants through the same API. The ASTs retain their original arrow tokens, and each message points back to its own source. A paired fixture can share expected semantic facts while checking source spans separately. [PlantUML sequence syntax](https://plantuml.com/sequence-diagram) · [Mermaid sequence syntax](https://mermaid.js.org/syntax/sequenceDiagram.html)

The shared model may express a feature supported by only one frontend. For example, a message arriving from outside the depicted interaction needs an external endpoint so that a participant query does not invent a service. Presentation features belong to the view. When a frontend recognizes a construct whose meaning it cannot yet represent, it retains the AST node and reports the semantic result as partial.

## What specifies each representation?

**Accepted decision.** Specify the observable contract at each boundary. Use a concrete grammar for text that people author, an abstract syntax and invariants for trees and graphs, and a versioned encoding for artifacts exchanged between tools. Internal stages can be specified and tested before committing to a file format.

| Boundary | Authority and form of specification |
|---|---|
| PlantUML text → expanded commands | A pinned Java release, its language guide and its compatibility fixtures define the target. Document recognized syntax by family using short grammar productions where helpful. Separately specify expansion order, include resolution, ambiguous inputs and error behavior through worked examples. [PlantUML guide](https://plantuml.com/guide) |
| Expanded commands → notation AST | diagrs owns the public abstract syntax. Specify node variants, child order, optional fields, recovery nodes and links to source. Define source ranges as half-open UTF-8 byte offsets within an identified file or expansion. An expansion map must support one authored invocation producing several commands. |
| AST → family model | diagrs owns the model and the lowering rules. Specify identity scope, name resolution, containment, endpoint types and event ordering. Consult OMG UML for the meaning of UML constructs such as ports and combined fragments. The PlantUML frontend also handles dialect features and non-UML families. [OMG UML 2.5.1](https://www.omg.org/spec/UML/2.5.1/About-UML) |
| Model → View | Borrow LikeC4's distinction between parsed, computed and laid-out views. Define diagrs rules for model identity versus view identity, source style precedence, visibility and layout hints. D2's progression from AST through resolved keys to graph and render target is a reference for assigning responsibilities. [LikeC4 view types](https://github.com/likec4/likec4/blob/9c5d75f87bec9df87dd0ebb6001c3e8caae9c5a4/packages/core/src/types/view.ts) · [D2 resolved IR](https://github.com/d2lang/d2/blob/605575967718641cd13baa8e360462be833bef7b/d2ir/d2ir.go) |
| View → layout → geometry | Specify the public graph and sequence inputs, constraint strengths, units, coordinate frames and output invariants. Use the documented ELK JSON format at the ELK adapter boundary. It already represents children, ports, labels, endpoint references and routed edge sections. [ELK JSON](https://eclipse.dev/elk/documentation/tooldevelopers/graphdatastructure/jsonformat.html) |
| Scene → exported artifact | Define the scene's paint order, transforms, text placement and source associations. Follow the published SVG and PNG formats for the artifacts. [SVG](https://www.w3.org/TR/SVG2/) · [PNG](https://www.w3.org/TR/png-3/) |

Each boundary specification records the input and output types, the information preserved by the transformation, and at least one example that a consumer can check. The hidden-edge fixture below illustrates this convention.

Source inspection, expansion and AST traversal are independently accessible. For a supported local macro, each generated command maps to its invocation, definition and include chain. Recovery returns recognized constructs and located diagnostics per block. Strict validation succeeds only for complete, error-free analysis. The runtime can report unclassified input when it cannot establish dialect validity. The compatibility suite records Java's acceptance or rejection independently.

### Following a reference through the pipeline

The C4 Container fixture exercises standard-library includes, PlantUML preprocessing and structural analysis together. In PlantUML 1.2026.2 the fixture expands to rectangles with `<<person>>` and `<<container>>` stereotypes and an ordinary labeled arrow. The frontend reads the library definitions, parses their expanded commands through the same structural parser as handwritten input, and retains the invocation chain. A rectangle's structural kind and its stereotype are independently queryable. [C4 acceptance case](../openspec/changes/archive/2026-12-02-expand-plantuml-conformance/specs/notations/plantuml/c4-container-input/spec.md)

Suppose a procedure in an included file declares a component with alias `API` in package `Sales/Internal`. The main file contains `API --> Q`. An editor can select the procedure invocation in the source document. The expanded AST contains the declaration and the alias token in the arrow. The model contains an edge between two resolved elements and the explicit parent chain from the component to `Internal` to `Sales`. A tool can navigate from the edge to its line and from the generated component to its invocation and definition.

A model element and its occurrence in a view have separate identities. The same component can appear in several views with different positions. A hidden directional edge remains available to a dialect-aware validator and contributes an ordering hint in the view. Its stroke can be omitted from the scene. The LikeC4 model and view implementation is a reference for this boundary.

### Inspection across notations and families

A consumer selects a frontend to read a document. It can then inspect each analyzed block by its family key using the same API regardless of the input notation. Syntax inspection uses the frontend's AST. Semantic inspection uses the family's typed model and registered projection. Equivalent diagrams in two notations yield the same semantic facts and retain their own source IDs, ranges and diagnostics. Containment and relations, branch-local events and time series keep their respective family semantics.

Every inspected block exposes identity, family when recognized, completeness and diagnostics. When a frontend recognizes a block but cannot produce a model, report that condition and retain its source. When a model exists but its projection is unavailable, report the missing inspector and preserve access to the typed model. Registered extensions can supply both kinds of inspector. The native CLI and browser expose the families compiled into their distributions. [Inspection change](../openspec/changes/archive/2026-12-02-generalize-diagram-inspection/proposal.md)

### Checking diagram entities against a component catalog

Enumerate the resolved elements of the selected diagram block from its semantic model, including elements introduced by includes, macro expansions and implicit declarations. Each result exposes its model-local identity, family-specific kind, declared alias if present, display name, containment path where applicable, and source origin. Count each element once across its declarations and uses. To check only what a particular view shows, select the model identities referenced by that view. Parsing diagnostics accompany the result so the caller can detect a partial inventory.

The architecture repository supplies the matching policy. It chooses the element kinds to check, which can include component nodes, selected C4 constructs or sequence participants explicitly mapped to services. It also supplies the catalog key convention. For example, given `component "Payment API" as PAY` in package `Billing`, a repository mapping can associate `Billing/PAY` with catalog ID `payments-api`. A later change to the display label preserves that match. Report missing and ambiguous matches at the declaration or originating invocation. The catalog format and access method belong to the consumer.

### Layout and output

The graph engine takes a containment tree, relations crossing that tree, ports, measured labels and constraints. The sequence engine takes ordered participants, events, activations and fragments. The Activity engine receives a directed control-flow graph with measured nodes and guards in authored branch order. All three use the same text measurement service and return geometry to the scene builder.

| Family | Backend | Responsibilities |
|---|---|---|
| Compound graphs | Portable Graphviz dot by default for PlantUML Component, Class, Object, Use Case, Deployment and State when bundled. ELK Layered is the library default for other notations and builds without the portable engine. The native Graphviz installation is available through an explicit engine. [M3 evaluation](../crates/layouts/elk/README.md) · [Graphviz comparison and host coverage](compatibility/plantuml-classic-layout.md) | diagrs measures labels, defines shapes and ports, and translates dialect hints. The backend places containers and nodes, positions labels and routes edges. The adapter converts backend coordinates into the placed view. [ELK Layered](https://eclipse.dev/elk/reference/algorithms/org-eclipse-elk-layered.html) · [Rust port](https://docs.rs/elk-layout/latest/elk_layout/) |
| Sequence diagrams | Implement a sequence layout module in Rust against the shared sequence model. PlantUML's sequence implementation and its regression cases provide references. | Compute participant columns from measured headers and messages, assign vertical positions from event order and parallelism, then compute activation bars and fragment bounds. Both PlantUML and a future Mermaid frontend use this module. |
| Activity diagrams | Dedicated rank and track layout in Rust. | Place actions and terminals, split ordered branches at a decision, rejoin at a merge, and place routes and guard labels. |

**Accepted requirement.** Structural, sequence and Activity layout engines are configurable and replaceable through the public Rust library API. An application can supply its own implementation of a family's layout contract. Built-in and caller-supplied engines receive the same measured input and return placed geometry keyed by view identities. The same view can be laid out again with another engine and passed to the existing exporters.

Public placement uses logical pixels in a single root-view frame. The top-left origin has x increasing to the right and y increasing downwards. Container and node bounds, port anchors, label positions and edge routes all use that frame. Adapters convert backend-local coordinates at the boundary. Structural routes may be polylines or cubic subpaths in semantic source-to-target order. Presenters retain the cubic controls in the shared scene and use endpoint tangents for decorations. Exporters apply output scaling. A model-backed occurrence resolves through the view to the element or relationship and its source origin, independently of the chosen engine.

Default PlantUML placement should approximate the reference diagram's proportions
and reading density. Compare native SVG width and height at a common scale.
For sequences also measure participant spacing and vertical distances between
message arrows, including the space consumed by fragments. For hierarchical
graphs check orientation, rank gaps and container padding against a working
PlantUML ELK reference where available. Keep text readable and preserve room for
ports, labels and activation bars. Document outliers with their layout reason.

A caller can configure a default per family and override it for one layout call. Selection uses an explicit call override, a diagrs-specific source selector, the notation’s engine request, the application default and the library default in that order. Preserve source directives and their locations for diagnostics. An unavailable or incompatible selection produces a diagnostic identifying the request and family. Any fallback must be visible to the caller. Semantic effects of directives, such as parallel events in Teoz, survive an engine override.

Expose common settings in family terms, for example preferred rank spacing for graphs or participant spacing for sequences. Accept engine-specific tuning through the chosen adapter's own configuration. Adapters declare their capabilities and diagnose unsupported settings. Configuration belongs to the layout request or application instance so independent callers can render the same view concurrently with different settings.

A constraint carries its scope, strength and origin. An unsatisfied requirement produces a diagnostic. The engine can return a placed view with a warning for an unmet preference. The PlantUML adapter assigns strength according to the particular construct. Font changes require remeasurement and layout. A fill color change only affects painting.

The default PNG path rasterizes the SVG representation of the shared scene. [Output contracts and tests](../crates/diagrs-graphics/README.md) Rust modules provide the initial extension points for frontends, layout engines and exporters. The native CLI and browser binding introduce a versioned public projection for inspection results. The schema covers only the exchanged facts, diagnostics and syntax. Full internal model serialization and a dynamic plugin protocol remain separate design questions. [Distribution interfaces](module-architecture.md#distribution-interfaces)

## Compatibility fixtures

**Accepted fixture format.** Store the authored input files with their relative include paths and a JSON document of expected facts. Record the case origin, upstream revision where applicable, Java version, expected acceptance or diagnostic, and assertions for each diagram block. JSON Schema describes the structure of the expectation document. Stage-specific checks verify cross-object facts such as a port's owner or the branch containing a message. The exact JSON field names and first schema version remain open. [JSON Schema 2020-12](https://json-schema.org/draft/2020-12)

For a component diagram declaring `A` and `B` with the command `A -[hidden]right-> B`, record these expectations:

| Stage | Expected fact |
|---|---|
| Notation AST | The relationship carries both the hidden modifier and the rightward direction hint. Its source range identifies the command. |
| Semantic model | The source resolves to component A and the target to component B. A validator can identify the relationship as hidden. |
| View and layout input | The view passes the preference to place A to the left of B to the graph layout engine. |
| Scene | The relationship contributes zero visible edge strokes. |

These assertions let a validator detect loss of the hidden link even when both components render correctly. The case comes from the [frontend evaluation](reference-audit.md).

| Fixture group | Example assertion |
|---|---|
| Preprocessing | A local include and procedure invocation declare exactly one component with the requested alias. Diagnostics identify the correct file. Cover nested includes, conditional branches and the C4 standard library separately. |
| Structural diagrams | A port belongs to the expected component and has the correct kind. A dependency crosses the expected package boundaries. A hidden edge retains its direction and its style remains available to analysis. |
| Sequence diagrams | Messages stay in their branch, parallel messages retain their relationship and activations have the expected endpoints. Use upstream Teoz and arrow examples. |
| Invalid or unsupported input | A Java syntax error, a valid construct the implementation cannot interpret, and a partial editor result have distinguishable outcomes. A dropped command prevents a full-success result. |
| Layout and output | A port lies on its container boundary, its edge terminates at the port, and required constraints hold. SVG and PNG share line breaks. |

Java syntax checking gives an acceptance result and family classification. Establish semantic expectations independently using the upstream test, a Java API, a structured export available for that family, or manual annotation of a minimal example. Candidate AST dumps help explain differences. Geometry tests assert invariants rather than matching pixel snapshots.

## Open decisions

See the [implementation roadmap](roadmap.md) for the milestones that exercise these decisions.

1. Choose the supported PlantUML release and define how to report constructs added later. Track coverage by family and construct.
2. Agree on the first public queries. Candidates are locating an edge in source, enumerating dependencies across a package boundary, and listing messages in a sequence branch.
3. Validate targeted parser extraction against the first public queries and M2 source contracts. [M1 parser reuse decision](reference-audit.md#m1-parser-reuse-decision)
