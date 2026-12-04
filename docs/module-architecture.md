# Target module architecture

The proposed target through the PlantUML component and sequence milestones is **10 production crates**: two shared contract crates, two diagram families, one notation frontend, two layout engines, two output adapters and one facade. Create each crate when its first roadmap milestone needs it. Mermaid and the extension examples below are outside that count. This document describes the intended Cargo workspace.

The planned distribution adds three Rust packages to this ten-crate baseline: the PlantUML shim, the native CLI and the browser binding. The browser's JS wrapper ships with the binding. Additional shims and notation crates extend the count as their capabilities arrive.

M1a first exercises core, the facade and optional graphics from a separate Cargo workspace member at `tests/pipeline-consumer/`. That test package supplies its own notation, family and render adapters. M2 and M3 reuse it alongside the production packages to check that third-party extensions still work. See the [OpenSpec implementation order](roadmap.md#openspec-implementation-order).

## Active structure — packages, roles and dependencies

The paths below are relative to the future workspace root. Each row represents one crate. The dependency column names direct project dependencies, using the short names from the table. Cargo features may enable optional dependencies.

| Short name | Target directory | Key Rust modules and responsibility | Direct dependencies |
|---|---|---|---|
| core | `crates/diagrs-core/` | `source`, `diagnostic`, `analysis`, `family`, `presentation`. Source files, origins, block results and contracts for family models and source-linked presentation data. | — |
| structural | `crates/families/structural/` | `model`, `query`; optional `presentation` with structural view, measured graph, placed graph and default component renderer. | core; graphics for presentation |
| sequence | `crates/families/sequence/` | `model`, `query`; optional `presentation` with interaction view, measured events, placed events and default sequence renderer. | core; graphics for presentation |
| behavioral | `crates/families/behavioral/` | `activity`, `state`, `timing`. Typed model queries and portable projections. Optional Activity, State and Timing presentation. State uses the structural compound graph contract. | core; graphics for presentation; structural for State presentation |
| process | `crates/families/process/` | Process identities, typed flow queries and source-linked authored geometry. Optional `presentation` measures labels, applies authored placement and paints the selected plane. | core, graphics with `presentation` |
| data | `crates/families/data/` | File trees, structured data and portable model projections. Optional outline presentation and placement. | core; graphics for presentation |
| bpmn | `crates/notations/bpmn/` | Namespace-aware XML AST, lowering and BPMN DI extraction. | core, process |
| plantuml | `crates/notations/plantuml/` | `document`, `preprocess`, `ast`, `lower`, `styles`. Owns PlantUML syntax, expansion, family dispatch and style precedence. | core, structural, sequence, behavioral, data |
| graphics | `crates/diagrs-graphics/` | `view`, `text`, `theme`, `layout`, `scene`, `raster`, `export`. Shared presentation contracts, default visual roles, geometry, paint primitives, raster buffer and artifact types. | core |
| elk | `crates/layouts/elk/` | General structural layout adapter. Translates measured graphs and constraints to backend requests and returns root-space geometry. [ELK evaluation](../crates/layouts/elk/README.md) | structural with presentation, graphics |
| graphviz | `crates/layouts/graphviz/` | Shared DOT writer and placement decoder for the Rust and native Graphviz engines. Owns the Graphviz C ABI loading and synchronization for the native engine. The facade selects the fixed PlantUML structural default. [Graphviz comparison and host coverage](compatibility/plantuml-classic-layout.md) | structural with presentation, graphics |
| tala | `crates/layouts/tala/` | Optional native structural adapter. Translates measured geometry, appearance and package constraints, then validates and imports TALA boxes and routes in root coordinates. | structural with presentation, graphics, pinned d2-rs-tala |
| sequence-layout | `crates/layouts/sequence/` | Places participant columns, messages, activation intervals and fragments. Default sequence engine. [M4 layout evidence](../crates/layouts/sequence/README.md) | sequence with presentation, graphics, core |
| activity-layout | `crates/layouts/activity/` | Places Activity nodes and directed flow tracks by rank and authored branch order. | behavioral with presentation, graphics |
| svg | `crates/formats/svg/` | Vector exporter. Writes scene primitives and placed text as SVG. | graphics |
| png | `crates/formats/png/` | PNG encoder, raster export composition and default SVG-backed rasterizer. | graphics, svg for the default rasterizer |
| diagrs | `crates/diagrs/` | `builder`, `analysis`, `inspection`, `render`. Public convenience API and composition root. Wires defaults and per-application overrides. | core; selected families, notations, graphics, engines and formats through features |

At milestone 2, the analysis path uses core, structural, plantuml and optionally the diagrs facade. Sequence joins that path at milestone 4. An application can also depend directly on a notation or family crate. The structural and sequence crates build with their presentation features disabled. The M8 behavioral families use the same analysis path. Graphics dependencies for all behavioral presenters are optional. The frontend resolves dialect-specific style precedence and visible labels into source-linked presentation data accompanying the model. The default presenters combine those properties with shared visual roles before measurement. Exporters consume the resulting scene.

The arrows below point from a consumer to the package it imports. Optional imports from the facade are grouped in the table above.

```mermaid
flowchart LR
    app["Application"] --> facade["diagrs"]
    cli["plantuml shim"] --> facade
    native["diagrs CLI"] --> facade
    js["Browser JS wrapper"] --> wasm["WASM binding"] --> facade
    facade --> puml["PlantUML frontend"]
    facade --> data
    puml --> structural["Structural family"]
    puml --> sequence["Sequence family"]
    puml --> behavioral["Activity, State and Timing families"]
    puml --> data["Files and structured-data families"]
    data --> core
    data -. presentation .-> graphics
    behavioral --> core
    structural --> core["Core analysis contracts"]
    sequence --> core
    elk["ELK adapter"] --> structural
    sl["Sequence layout"] --> sequence
    al["Activity layout"] --> behavioral
    structural -. presentation .-> graphics["Graphics contracts"]
    sequence -. presentation .-> graphics
    behavioral -. Activity presentation .-> graphics
    svg["SVG exporter"] --> graphics
    png["PNG exporter"] --> graphics
    png -. default rasterizer .-> svg
    graphics --> core
```

BPMN analysis composes the optional BPMN frontend and process family by public
registration. The process model contains semantic facts, with authored planes
attached to the block as separate presentation data. For a facade with no
PlantUML dependency, use `diagrs` with `default-features = false`. PlantUML
remains enabled by default. Existing applications using that setting with
the `diagrs::plantuml` re-export can add `features = ["plantuml"]`.

With process presentation enabled, the facade selects an authored plane by
diagram or plane ID and the process family paints its occurrences. The
authored placement adapter retains relative geometry in root-view coordinates.
The existing SVG and PNG exporters consume the same scene.

The facade's `uml-render` feature registers Class, Object, Use Case,
Deployment and State over the measured compound graph. These pipelines register
ELK and the Graphviz engines enabled on the host.
The family presenters choose glyphs and resolve measured labels before
placement. Timing has a separate replaceable layout contract, with ordered
lifeline bands and one tick placement shared by their changes and messages.
The common scene exporters handle both paths. Analysis retains the same
dependency boundary without rendering features.

### Distribution interfaces

| Consumer | Planned package and artifact | Responsibility |
|---|---|---|
| Scripts and people using diagrs directly | [`crates/apps/diagrs-cli/`](../crates/apps/diagrs-cli/README.md) → Cargo package `diagrs-cli`, binary `diagrs` | Select notation, validate, inspect AST or semantic facts, list capabilities and render a selected block using a chosen layout and output format. Owns its command syntax, streams and process statuses. |
| Existing PlantUML integrations | `crates/apps/plantuml-cli/` → `diagrs-plantuml-cli`, binary `plantuml` | Reproduce the pinned tool's argv, streams, output naming and statuses for verified invocations. |
| Frontend applications | [`crates/bindings/wasm/`](../crates/bindings/wasm/README.md) → `diagrs-wasm` plus its JS wrapper | Adapt in-memory sources, virtual resources and fonts to the facade. Expose browser ES modules, TypeScript types, structured analysis and rendered artifacts from a version-matched npm package. |
| Existing Mermaid CLI integrations (optional) | `crates/apps/mermaid-cli/` → `diagrs-mermaid-cli`, binary `mmdc` | Use the Mermaid frontend and the shared sequence pipeline for verified upstream commands. |

Each entry point calls the public facade directly. The native CLI and JS wrapper share a versioned, serializable projection of block diagnostics, syntax and family facts. The facade owns the [portable inspection schemas](../crates/diagrs/schemas/README.md) and uses source IDs and half-open UTF-8 byte ranges. Rust callers retain their typed models. Each host owns its I/O, explicit permissions and resource resolver. Each shim has its own upstream oracle, invocation matrix and installation path. Installing the native CLI or JS package leaves the choice of installing a shim to the consumer.

The PlantUML frontend parses standalone Files, JSON and YAML bodies directly from
authored text. The data family crate owns the source-linked file tree and
notation-independent structured-data model, their portable projections and
the optional Files outline and structured-data table presenters and layouts. The existing exporters consume the
resulting scene.

### Extension points

| Role | Receives → returns | Selection and ownership |
|---|---|---|
| Notation frontend | Files, input options and resource resolver → notation-specific AST and per-block analysis results | The application selects a frontend. Each frontend recognizes its own block forms and lowers into one or more families. Direct callers retain the concrete AST type. |
| Semantic family | Typed model → family-specific queries | A family crate defines the model types and query semantics. A frontend can produce those types even if no presentation implementation is installed. |
| Family presenter / renderer | Model and presentation data → view; styled view and text metrics → measured input; view and compatible placement → scene | Selected for the family before measurement. The default ships in the family crate's presentation module. Another crate can supply a renderer with different glyphs, decorations or label policies. |
| Layout engine | Family's measured input and constraints → family's placed geometry and diagnostics | Select by family, source hint, application configuration and per-call override as defined in the [layout contract](architecture.md#layout-and-output). The presenter owns painting. |
| Semantic inspector | Analyzed block with a typed family model → portable model facts | The family supplies a projector for its model type. The facade dispatches by registered family and wraps the result for Rust, CLI and browser consumers. The registered frontend supplies its own syntax projector for its retained AST. The core provides typed projection and source-location contracts. |
| Raster backend | Scene, scale and font resources → pixel buffer | An application may supply a rasterizer to the PNG output adapter. The default uses the SVG exporter and resvg. A direct scene rasterizer can produce the same buffer contract. |
| Output adapter | Scene and export options → artifact bytes and media type | SVG writes vector commands directly. PNG obtains pixels from its selected rasterizer and encodes them. A caller may also consume the scene in memory. |

**Wiring rule.** A family is an open extension point. Its Rust types tie the model, view, measured input and placement together. Direct calls work with concrete types. For a heterogeneous application, the facade registers a typed family pipeline once and stores a callable adapter under its family key. It checks compatibility when pairing a frontend result with a presenter or a layout engine. Missing family support or an incompatible selection produces a located diagnostic where source information exists. Third-party crates implement the contracts and register new family keys when composing the application. The initial boundary is linked Rust code.

**Measurement rule.** A renderer that enlarges a component badge must account for its size when preparing the measured graph. The selected engine then places the larger box. A change to fill color can reuse geometry. A raster backend or output adapter consumes already positioned text and paths. This distinction allows a new visual style, layout algorithm or file encoding to be installed separately.

## Behavior — how requests use the modules

| Request | Participating modules in execution order | Observable result |
|---|---|---|
| Run an existing PlantUML script | Shell → `plantuml` parses arguments and reads input → facade analyzes blocks → syntax result or registered presenter, layout and exporter → CLI writes streams or named files | The script receives the expected artifact, diagnostic and exit status for its invocation. |
| Inspect a diagram in a browser | JS initializes the module → WASM passes source and permitted virtual files to the facade → JS receives block results and requests SVG for a selected block | The page can display the diagram and navigate to an authored range, including for non-ASCII text. |
| Validate components against a catalog | Application → plantuml scans blocks and expands local includes using the supplied resolver → typed PlantUML AST → structural model → application's catalog matcher | One element per resolved identity. Missing matches point to declarations or macro invocations. Recovery can expose a partial inventory. Strict validation fails on lost meaning. The caller can stop after expansion or AST inspection. |
| Render a nested component diagram | structural presenter builds the implicit view and resolves presentation data → shared text service measures labels → selected structural engine places the graph → structural presenter builds the scene → svg or png | A hidden directional edge affects placement and contributes zero painted strokes. Ports, labels and routes use one root frame. Both exports consume the same label breaks. |
| Override a sequence engine for one call | plantuml lowers Teoz events → sequence presenter measures the view → diagrs selects the override → engine returns placed events → sequence presenter builds the scene → selected output | Both engines receive the same parallel group. The next call can use the application's sequence default. A future Mermaid frontend enters the same flow at the sequence model. |
| Select a component in an interactive drawing | Application obtains the source association of a scene item → view occurrence → structural element or relation → source map | The editor can select the authored command. For a generated component it can also navigate to the macro definition. Decorative primitives may share an occurrence or carry no source association. |

The PlantUML frontend owns permission checks and the expansion budget. Each
application supplies its own grants and resolver. Expansion checks the grant
before asking for a resource, and the resolver validates the destination before
reading it. Nested expansions share the active budget and retain the authored
request span. The facade dispatches to the registered frontend. Its renderer
takes analyzed blocks. [Input options and resolver contract](../tests/pipeline-consumer/README.md#plantuml-input-permissions-m4a)

## Passive structure — data, ownership and identity

| Data | Owner and relationships | Invariant |
|---|---|---|
| Source file, diagram block, expansion and origin map | core owns file and expansion identities. plantuml owns its document syntax, including block boundaries, directives and the expanded AST. | A span is a half-open UTF-8 byte range in an identified file or expansion. One authored invocation can produce several AST nodes, each with its own expansion span. |
| Block analysis result | A block has a family key, typed model when recoverable, source-linked presentation data, completeness and diagnostics. | A partial block remains identifiable as partial through public queries. A file may contain several blocks and families. |
| Structural model | Elements include containers and ports. Elements have at most one containment parent. Relations reference resolved endpoints. An endpoint can identify a port and its owner. | A model-local ID identifies an element or relation within its block. Aliases, labels and external catalog keys have their own meaning. |
| Sequence model | Participants, messages, external endpoints, fragments, branches, activation intervals and parallel groups. | Branch event order is explicit. Parallelism is an explicit relation. An external endpoint contributes no synthetic participant to the inventory. |
| View and measured input | A view belongs to one family and contains occurrences, labels, computed styles and constraints. The presenter associates occurrences with model IDs and prepares family-specific measurements. | Two occurrences can refer to the same semantic object. Constraints carry strength, scope and origin. A measurement is valid for the selected presenter, style and font resources. |
| Placed view | Family-specific geometry keyed by the measured view's occurrence IDs; for example, port anchors and routes or lifeline columns and activation bounds. | Logical pixels, top-left root origin, x to the right, y downwards. The engine adapter converts nested backend frames once. |
| Scene, pixels, artifact | graphics owns grouped paths, fills, strokes, clipping, placed text and optional occurrence references. A raster buffer specifies dimensions, stride, pixel format and alpha convention. An output artifact owns its bytes and media type. | Export scale affects device coordinates. Queries still refer to the original model and view. Rasterizers agree with encoders on buffer metadata. |

The trace for an authored connection is **scene stroke → view edge occurrence → model relation → PlantUML command → file range**. The hidden-edge test stops at the view occurrence because painting omits the stroke. For a catalog query the traversal starts at the model and goes directly to source.

### Formatted labels

Each frontend maps its text syntax into a shared presentation document with ordered blocks, styled spans, links and resource references. The semantic family keeps its identifiers and readable names. With a font and width constraint, the graphics text service measures line boxes, baselines and embedded assets. Each layout engine places those measured labels by occurrence ID. The presenter reuses the positioned content for SVG and PNG. A width change requires measurement for the new width before export. Rust
consumers attach `diagrs_core::rich_text::RichDocument` values via each family's
typed `Presentation`. The semantic objects retain their IDs and authored
names. Each `Located` block or run supplies ordered associations to authored
and expansion byte ranges. `RichDocument::plain_text()` returns readable
content without shaping, resource resolution or layout. The portable v1 and
v2 projections keep their existing payloads.

`Font::measure_rich` resolves declared and inherited run styles against the
explicit font set. It produces positioned glyph, rule, background, decoration
and asset fragments with their origins. The default layouts place the resulting
label bounds by occurrence. An engine can supply `label_widths` from its
provisional placement, and the pipeline remeasures and places again using those
widths. Each exporter paints the same scene fragments. Only explicit effective
background fills add a color behind a run, while diagram frames and notes
continue to supply their family backgrounds. [Rich text contract](../openspec/changes/support-rich-text-and-plantuml-creole/design.md)

## Extension walkthroughs

| Extension | Work owned by the extension | Acceptance check |
|---|---|---|
| Mermaid sequence, existing semantics | Add `crates/notations/mermaid/` with its parser, typed AST, lowering and source mapping. Register it with the application's existing sequence pipeline. | Two paired inputs yield two participants and one directed message through the same query. Each frontend navigates to its own arrow token. Both can use the same sequence engine and SVG exporter. |
| Replace structural placement | Supply a Rust crate implementing the structural layout contract, declare its supported constraints, and register it as an override. | On the nested-port fixture, export a route from the replacement engine and resolve its view ID to the original edge. A later call can still use ELK if selected. |
| Change diagram appearance | Supply a structural presenter that adds a second text band to component boxes. Prepare its measured size and emit the band as scene primitives. | Both the default and replacement engines receive the increased height; existing SVG and PNG outputs show the band. |
| Change rasterization or add an output | Supply a direct scene rasterizer and select it for PNG, or register a PDF vector exporter that translates scene primitives into PDF. These are separate extensions. | For the former, the same PNG encoder accepts the replacement buffer. For the latter, an existing computed scene can produce PDF while retaining line breaks and placement. |
| Introduce a new semantic type in an existing family | A repository-specific component role can use a qualified role key on an existing structural element. A new endpoint or event with distinct behavior requires a typed extension and query rules in the owning family, or a separately registered family if its invariants differ. | A consumer can query the role or new behavior explicitly. An unhandled semantic construct produces a diagnostic and partial analysis, preserving its source. |

### Worked example — a scheduling notation with its own semantics

Suppose an external team wants a scheduling DSL with tasks, dependencies, milestones and calendar dates. It needs to answer “which tasks finish before release?” and to place tasks on a time axis. Treat it as a new family, coexisting with structural and sequence diagrams.

An illustrative document contains two declarations, `task Build from 2026-10-01 to 2026-10-03` and `milestone Release on 2026-10-05 after Build`. The early-completion query should return Build. A relation connects the two resolved IDs. The source span for Release still selects the declaration after changing the diagram from days to weeks.

1. **Input.** The team's notation crate parses its syntax and retains spans for task names, date literals and dependency references. It lowers a release milestone and a dependent task into a schedule model.
2. **Analysis.** A schedule family crate defines task and milestone identities, dependency resolution, date intervals and cycle diagnostics. Its query returns tasks finishing before the release date and navigates to their declarations. At this point analysis-only clients can use the extension.
3. **Presentation.** The family defines a schedule view, measured lane labels and a placed form with task bars, time ticks and dependency routes. Its presenter emits rectangles, paths and placed text. Its time-axis engine can live in the same external package initially and can be replaced through its typed layout contract.
4. **Composition.** The application registers the notation and schedule family pipeline, then chooses an installed output. The generic facade dispatches by the new family key. The SVG exporter handles the existing scene primitives. PlantUML, the structural and sequence models, and their layout engines have no dependency on this extension.
5. **Test of the boundary.** Load the extension from a consumer crate. Query task dates without presentation features, then render the same model with two different time scales to SVG and PNG. Verify that bar positions change while task identities, dates and source spans stay fixed. A missing schedule engine should affect the render request only.

A new visual effect that needs an additional scene primitive is a different case. That changes the graphics contract and calls for an exporter capability check or a defined approximation. Building on the existing primitives keeps an extension local to its owning crate.
