# Implementation roadmap

The proposed first deliverable is a Rust library that reads an existing PlantUML component diagram and exposes enough information for an architecture repository to check its component catalog. The same diagram then exercises layout and export. Sequence diagrams provide a second family with different semantics. The [architecture](architecture.md) defines the representation contracts. The [frontend evaluation](reference-audit.md) records the current evidence for reuse.

## OpenSpec implementation order

The [dialect support matrices](compatibility/README.md) record verified and planned input support. Completed changes live in the [archive](../openspec/changes/archive/) and their active contracts live in [the main specifications](../openspec/specs/).

Follow the rows from top to bottom for a single implementation stream. The dependency column identifies work that can start earlier when contributors work in parallel.

| Milestone | Change | Implementation dependency |
|---|---|---|
| M1 | [establish-plantuml-baseline](../openspec/changes/archive/2026-12-02-establish-plantuml-baseline/proposal.md) | First change |
| M1a | [exercise-pipeline-contracts](../openspec/changes/archive/2026-12-02-exercise-pipeline-contracts/proposal.md) | After M1. Establishes the public contracts and external consumer used by M2 and M3. |
| M2 | [analyze-plantuml-components](../openspec/changes/archive/2026-12-02-analyze-plantuml-components/proposal.md) | M1 fixtures and parser reuse decision, M1a analysis contracts |
| M3 | [render-component-diagrams](../openspec/changes/archive/2026-12-02-render-component-diagrams/proposal.md) | M2 component analysis, M1a render contracts |
| M4 | [support-plantuml-sequences](../openspec/changes/archive/2026-12-02-support-plantuml-sequences/proposal.md) | Analysis can start after M2. Rendering also needs the scene and exporters from M3. |
| M4a | [configure-plantuml-input-permissions](../openspec/changes/archive/2026-12-02-configure-plantuml-input-permissions/proposal.md) | After M2. Can run alongside M4. Establishes explicit opt-ins before expanding external resource access or directive execution. |
| M5 | [expand-plantuml-conformance](../openspec/changes/archive/2026-12-02-expand-plantuml-conformance/proposal.md) | Corpus work can start after M1. Library evaluation uses M4a permissions. Release claims use evidence from the implemented families. |
| M5a | [publish-compatibility-examples](../openspec/changes/archive/2026-12-02-publish-compatibility-examples/proposal.md) | Uses the consumer fixtures and M5 conformance evidence. Later dialect and shared-feature changes can publish new cases through the same format. |
| M5b | [provide-plantuml-cli](../openspec/changes/archive/2026-12-02-provide-plantuml-cli/proposal.md) | Uses M1 oracle fixtures, M3/M4 renderers and M4a permissions. Can proceed alongside M5a and later UML coverage. |
| M5c | [provide-native-cli](../openspec/changes/archive/2026-12-02-provide-native-cli/proposal.md) | Uses M2–M4a public analysis, rendering and permissions. Owns the initial portable analysis result shared with M5d. Independent of PlantUML CLI parity. |
| M5d | [provide-browser-wasm](../openspec/changes/archive/2026-12-02-provide-browser-wasm/proposal.md) | Target and packaging probes can start alongside M5c. Browser acceptance uses the same analysis result contract and fixtures. |
| M6 | [complete-plantuml-shared-features](../openspec/changes/archive/2026-12-02-complete-plantuml-shared-features/proposal.md) | M4a policy and M5 comparison cases. Shared-language work can overlap with M7 and M8. |
| M6a | [render-c4-container-example](../openspec/changes/archive/2026-12-02-render-c4-container-example/proposal.md) | M5 library expansion, M5a gallery and M6 shared presentation. Render the person pictogram, stereotypes, technology and library colors on the unchanged C4 case. |
| Gallery | [publish-upstream-previews](../openspec/changes/archive/2026-12-02-publish-upstream-previews/proposal.md) | Add the pinned upstream rendering alongside each M5a/M6 gallery result, including cases with partial or missing diagrs output. |
| M6b | [support-rich-text-and-plantuml-creole](../openspec/changes/support-rich-text-and-plantuml-creole/proposal.md) | Uses M6 shared syntax, M6a C4 presentation and the paired gallery. Shared text measurement serves both layout families. Can run alongside M7 model work. |
| M7i | [generalize-diagram-inspection](../openspec/changes/archive/2026-12-02-generalize-diagram-inspection/proposal.md) | Extend M5c portable inspection and the M1a consumer fixture. Shared by current and future families, including M8. |
| M7m | [model-structural-uml](../openspec/changes/archive/2026-12-02-model-structural-uml/proposal.md) | Class, Object, Use Case and Deployment model contracts build on M2 and can start alongside M7i. Portable acceptance uses M7i. |
| M7p | [lower-plantuml-structural-uml](../openspec/changes/archive/2026-12-02-lower-plantuml-structural-uml/proposal.md) | PlantUML AST and lowering into M7m, verified through M7i and the M5 oracle. |
| Class input follow-up | [expand-plantuml-class-input](../openspec/changes/archive/2026-12-02-expand-plantuml-class-input/proposal.md) | After M7p. Start with the known enum diagnostic and verify detailed classifier/member facts. |
| M8 | [support-plantuml-behavioral-uml](../openspec/changes/archive/2026-12-02-support-plantuml-behavioral-uml/proposal.md) | Family composition and M5 harness. Activity (current and legacy syntax), State and Timing. Family inspection uses M7i. Independent of M7m and M7p. |
| Activity rendering | [render-activity-diagrams](../openspec/changes/archive/2026-12-02-render-activity-diagrams/proposal.md) | After M8. Publish Activity SVG/PNG for styled branching and mixed sequence/activity files. |
| Remaining UML rendering | [render-remaining-uml-families](../openspec/changes/archive/2026-12-02-render-remaining-uml-families/proposal.md) | After M7p, Class signature support and M8. Deliver Class (including packages), Object, Use Case, Deployment, State and Timing with paired previews. |
| Optional | [add-mermaid-sequence-frontend](../openspec/changes/archive/2026-12-02-add-mermaid-sequence-frontend/proposal.md) | Shared sequence model and rendering from M4. Can proceed alongside M5. |
| Optional | [provide-mermaid-cli](../openspec/changes/archive/2026-12-02-provide-mermaid-cli/proposal.md) | After the optional Mermaid sequence frontend. A second independently installable compatibility command. |
| BPMN input | [analyze-bpmn-xml](../openspec/changes/archive/2026-12-02-analyze-bpmn-xml/proposal.md) | Uses the M7i projector contract. Independent of PlantUML presentation fixes. Authored-plane rendering follows this analysis slice. |
| BPMN rendering | [render-bpmn-di](../openspec/changes/archive/2026-12-02-render-bpmn-di/proposal.md) | After analyze-bpmn-xml. Render the selected authored plane through shared SVG/PNG exporters. |
| Non-UML Files and JSON | [support-plantuml-files-and-json](../openspec/changes/archive/2026-12-02-support-plantuml-files-and-json/proposal.md) | Uses the existing projector, scene and gallery. Can proceed alongside UML family rendering. |
| PlantUML batch compatibility | [improve-plantuml-batch-compatibility](../openspec/changes/archive/2026-12-03-improve-plantuml-batch-compatibility/proposal.md) | Verify the SVG pipe invocation and establish the reusable batch acceptance gate. Continue in the order below. |

## PlantUML compatibility implementation order

Finish and review the current implementation checkpoint first. Continue one change at a time in the project checkout on the same branch. Start each change from the preceding verified commit. This sequence takes precedence over the parallel scheduling guidance below. The private replay provides priorities and a regression gate. Each owning change defines its own completion criteria and uses original synthetic fixtures for repository evidence.

| Order | Change | Acceptance focus |
|---|---|---|
| 1 | [Batch CLI](../openspec/changes/archive/2026-12-03-improve-plantuml-batch-compatibility/proposal.md) | Exact SVG pipe invocation and ordered batch output. |
| 2 | [Sequence syntax](../openspec/changes/archive/2026-12-03-expand-plantuml-sequence-syntax/proposal.md) | Complete numbering, combined fragments, arrow grammar and lifetimes. |
| 3 | [Style cascade](../openspec/changes/archive/2026-12-03-complete-plantuml-style-cascade/proposal.md) | Complete the style inventory, including strokes, named colors, branch fills and structural label width. |
| 4 | [Visibility and grouping](../openspec/changes/archive/2026-12-03-complete-plantuml-visibility-and-groups/proposal.md) | Complete the view directive inventory, including participant boxes, structural direction hints and the Use Case layout regression. |
| 5 | [Comments](../openspec/changes/archive/2026-12-03-complete-plantuml-comments/proposal.md) | Verify the comment scanner and data block framing before the YAML adapter. |
| 6 | [Class and ER](../openspec/changes/archive/2026-12-03-expand-plantuml-class-er-input/proposal.md) | Complete the reproduced classifier and ER syntax with typed and rendered evidence. |
| 7 | [State](../openspec/changes/archive/2026-12-03-expand-plantuml-state-input/proposal.md) | Correct alias-first declarations and triage remaining behavioral inputs. |
| 8 | [YAML and JSON presentation](../openspec/changes/archive/2026-12-03-support-plantuml-yaml-input/proposal.md) | Inspect basic YAML, render shared JSON and YAML tables, and verify mixed batch framing. |
| 9 | [Bounded preprocessing](../openspec/changes/archive/2026-12-03-complete-plantuml-library-preprocessing/proposal.md) | Complete the bounded library profile, including simple literal definitions under opt-in permissions. |
| 10 | [Creole](../openspec/changes/support-rich-text-and-plantuml-creole/proposal.md) | Verify the applicable text integration points for annotation completion. |
| 11 | [Annotations](../openspec/changes/complete-plantuml-annotations/proposal.md) | Complete note attachments across families, including colored notes on sequence messages. |
| 12 | [Conventional structural layout](../openspec/changes/archive/2026-12-03-add-plantuml-classic-layout/proposal.md) | Compare conventional graph layout with ELK on shared views and verify host defaults and the explicit ELK pragma. |
| 13 | [TALA evaluation](#tala-evaluation) | Compare an optional TALA adapter with ELK and Graphviz on the same measured architecture graphs. |
| Follow-up | [Optional TALA and PlantUML layout hints](../openspec/changes/add-structural-tala-layout/proposal.md) | Build on the TALA evaluation. Ship native opt-in selection and verify diagram-scoped overrides and package hints with unchanged Java, ELK and DOT controls. |

Continue the remaining shared-feature changes in dependency order. The [style authoring and host follow-up](../openspec/changes/complete-plantuml-style-authoring-and-hosts/proposal.md) tracks the visual cases deferred at Style Cascade acceptance. Keep Mindmap as a separate follow-up.

### TALA evaluation

After the conventional layout change, prototype an optional structural adapter using `d2-rs-tala`. Reuse the measured graph, occurrence identifiers, and shared scene exporters. Start from the reference revision `3d5c615`, whose direct Rust API was verified with a nested node and labeled cross-container edge.

Run TALA with a fixed seed on the same synthetic graphs as ELK and Graphviz. Check nested containment, explicit port anchors, required ordering, label clearance, crossings, and route readability. Record layout time, dependency and toolchain requirements, and native and browser availability before deciding which hosts should offer the adapter. [TALA Rust source](https://github.com/nelsonjchen/d2-rs/tree/3d5c615d23b8b567373c6f9fedc28df4adac03c8/crates/d2-rs-tala)

## Shared PlantUML completion order

Start comments and include selection in parallel. Keep the existing Creole owner for markup and links, including family-specific text positions. The UML rendering change supplies missing presenters. The remaining matrix rows retain their observed status until verified. Additional pragmas are deferred. The bounded TIM and default-off permission contracts still apply.

| Change | Dependencies and parallel ownership |
|---|---|
| [Inline and multiline comments](../openspec/changes/archive/2026-12-03-complete-plantuml-comments/proposal.md) | Ready. Own the comment scanner in document.rs. Coordinate block framing with Files/JSON. |
| [Local include selectors and subparts](../openspec/changes/archive/2026-12-02-complete-plantuml-include-selection/proposal.md) | Ready. Own selection and resource identities in preprocess.rs. Coordinate scanner interfaces with the comments owner. |
| [Stereotype visibility and structural grouping](../openspec/changes/archive/2026-12-03-complete-plantuml-visibility-and-groups/proposal.md) | After the initial wave; coordinate structural presenter edits with remaining UML rendering. Can overlap URL and TIM work. |
| [Style selectors and skin parameters](../openspec/changes/archive/2026-12-03-complete-plantuml-style-cascade/proposal.md) | After the initial wave. Coordinate glyph and measurement contracts with UML and Creole; avoid simultaneous edits to the same presenters. |
| [Opt-in URL resources](../openspec/changes/archive/2026-12-03-complete-plantuml-url-resources/proposal.md) | After include selection settles resolver identity. Native and browser host changes can overlap style work. |
| [Bounded library preprocessing](../openspec/changes/archive/2026-12-03-complete-plantuml-library-preprocessing/proposal.md) | After include selection; serialize edits to the preprocessing runtime. Themes and catalog consumers provide the acceptance corpus. |
| [Pinned themes and standard library](../openspec/changes/complete-plantuml-themes-and-stdlib/proposal.md) | Inventory and probe resources independently; implementation follows the style cascade and bounded library preprocessing. Consume URL support for remote themes. |
| [Document annotations and attached notes](../openspec/changes/complete-plantuml-annotations/proposal.md) | After active Creole Activity work and the relevant family presenters. Reuse their implementation and evidence. |
| [Remaining sprite and image resources](../openspec/changes/complete-plantuml-sprite-resources/proposal.md) | After Creole resource work. Coordinate missing formats with its owner; reuse the current image resolver, grants and budgets. |
| [Creole text and hyperlinks](../openspec/changes/support-rich-text-and-plantuml-creole/tasks.md) | Already in progress. Coordinate annotation positions with their family presenters and hand off remaining asset variants to the sprite resource change. |

## Milestones

The [target module architecture](module-architecture.md) specifies where each deliverable lives. M1a introduces core, optional graphics and the facade. M2 adds the PlantUML and structural family packages. M3 extends the graphics contracts and delivers structural presentation, graph placement and output adapters. M4 adds the sequence family and its layout engine.

| Milestone | Work | Completion criterion |
|---|---|---|
| 1. Establish the compatibility baseline | Choose the target Java PlantUML release. Promote a small set of reproducible cases into the project with their includes, provenance and independently reviewed JSON expectations. Use the existing parser evaluation to decide which parts to reuse, adapt or implement. | From a clean checkout, the same inputs reproduce the expected Java acceptance or rejection. The fixtures specify the semantic facts that exposed the candidate gaps, including nested packages, a hidden directional link and the origin of a macro-generated component. |
| 1a. Exercise pipeline contracts | Wire a consumer-defined test notation, typed family, presenter, layout engines and in-memory exporter through the public API. | An analysis-only build locates a missing catalog entry. A one-call engine override changes exported coordinates and preserves the painted relation's source. With no engine installed, rendering diagnoses the missing stage and the same model remains queryable. |
| 2. Deliver component analysis | Implement the PlantUML input path through preprocessing, source mapping, public AST and the structural model for the first cases. Expose element enumeration, resolved endpoints, containment and diagnostics. | A caller reads an unchanged diagram with nested packages and a locally included procedure, enumerates each component once, and checks aliases against a sample catalog. A missing match points to the originating source. An unsupported command makes the inventory visibly partial. |
| 3. Render the same component diagram | Build its implicit view, resolve styles, measure labels and pass the compound graph to a layout adapter. Generate a scene and export SVG and PNG. Evaluate ELK on the port and cross-container fixtures before selecting the default graph engine. | A labeled edge connects the intended ports across package boundaries. A hidden directional edge influences placement and contributes no visible stroke. A long label has the same line breaks in SVG and PNG. |
| 4. Deliver PlantUML sequence analysis and rendering | Lower sequence syntax into the family model and implement sequence layout using the shared text, scene and export stages. Cover branches, activation intervals, external endpoints and parallel messages. | On an upstream example and a small branch fixture, a caller can enumerate participants and query messages by branch in source order. The scene preserves activation intervals and parallel message placement. |
| 5. Expand PlantUML dialect coverage | Grow the conformance suite by family and language feature against the pinned Java release. Include multi-diagram files, standard library and C4 macros, styles, errors and real project inputs. Prioritize new families using the diagrams consumers need. | Each release identifies the tested families and constructs, known gaps, and results for unchanged documents. A drop-in compatibility claim names its version and scope and requires the acceptance and semantic checks for that scope to pass. |

Milestones 3 and 4 can overlap once component analysis establishes the frontend and source contracts. Sequence analysis can proceed while graph layout is under development. Sequence rendering can reuse the scene and exporters delivered in milestone 3. Compatibility checks run from milestone 1 onward.

Milestone 1 also exercises the semantic comparison from a clean checkout with a deliberately missing fact. Milestone 4 owns routing unchanged PlantUML sequence source through the public frontend. Milestone 5 delivers the C4 person/container/relationship query with authored call sites and demonstrates a previously failing Java-valid case passing on unchanged input. If C4 already passes at the start of milestone 5, use another verified gap for that before/after comparison.

**Graph engine selection in milestone 3.** Test the Rust ELK Layered adapter on nested packages with a labeled cross-boundary edge, explicit port sides and the hidden directional link. Check endpoint identity, port boundaries, label clearance and the requested relative order on a satisfiable example. Use Graphviz `dot` for comparison if a case fails, then decide whether to fix the adapter or support a second backend. Milestone 4 delivers a dedicated sequence engine. Its acceptance cases exercise event order, same-row parallel messages and enclosing fragments. [Layout responsibilities](architecture.md#layout-and-output)

**Engine replacement in milestones 3 and 4.** For each family, lay out the same view through the public API with a built-in engine and with a small caller-supplied test engine. Verify that changing a supported spacing option changes the corresponding geometry, that a per-call override takes precedence for that call only, and that both layouts retain view identities and can use the same SVG exporter.

## Distribution

The native `diagrs` executable and the browser JS/WASM package use the same Rust facade. The native executable exposes both compatibility modes, and release archives include sibling launchers for their command names. Browser releases provide an npm-compatible package with ES modules, TypeScript declarations and the matching WASM asset. Each distribution change tests its packed artifact in a clean consumer. See the [product interfaces and target package layout](module-architecture.md#distribution-interfaces).

## PlantUML command-line compatibility

Ship a `plantuml` launcher so scripts can select it on `PATH` and keep their PlantUML arguments. M5b starts with file and pipe rendering, syntax checks, help and version discovery. Test each invocation as an external process against the pinned Java release. Track option spellings, streams, status and output files in the [CLI compatibility matrix](compatibility/plantuml-cli.md). Extend the matrix as additional formats, commands and dialect features become available.

## PlantUML input coverage

The target is parsing unchanged documents and exposing source-linked, queryable meaning for all nine UML types listed in the [PlantUML input matrix](compatibility/plantuml.md). Component and Sequence continue alongside the seven additional types. The target also covers all shared language features across those inputs. Macro, function, conditional and loop evaluation has a bounded compatibility target: implement and document the subset needed by the supported fixtures and libraries, preserve call origins, and report a located diagnostic for unsupported evaluation. Keep broader TIM programs outside the support claim. The non-UML diagram list retains its separate scope.

| Milestone | Acceptance |
|---|---|
| M4a. Input permissions | With defaults, no external read or macro evaluation occurs. Enabling local includes and procedures leaves URL access disabled, including inside an included file or theme. A recording resolver and independent callers demonstrate enforcement. |
| M6. Shared language and default appearance | Unchanged fixtures exercise common document syntax, includes, themes, styles, pragmas, annotations, markup, sprites and view directives. Public input tests check origin, effective values and incomplete results for unsupported TIM. Unstyled component and sequence examples demonstrate the [built-in light theme](../openspec/changes/archive/2026-12-02-complete-plantuml-shared-features/specs/core/presentation/default-theme/spec.md). |
| M7. Structural UML | An analysis-only consumer inspects family facts from a consumer-defined input and from PlantUML. Compare class members and associations, object values and links, use-case relations and deployment containment. Each input retains its own AST and source spans. |
| M8. Behavioral UML | Query activity branches and joins in both syntaxes, state hierarchy and transitions, and timed lifeline events with their authored locations. |

Use the pinned oracle and per-block semantic evidence for each claimed subset. The matrix distinguishes intended coverage from the behavior already verified.

## Extension to a second notation

The first Mermaid sequence frontend verifies messages and alternative branches through the shared sequence family. Continue toward the same semantic coverage for equivalent Mermaid and PlantUML constructs. Start with optional fragments, activations, actor declarations, boxes and attached notes. For loops, parallel branches and participant lifetimes, specify the missing family facts before lowering either dialect. Each frontend retains its syntax and source ranges. The [Mermaid matrix](compatibility/mermaid.md#planned-shared-sequence-semantics) distinguishes verified input from planned coverage.

Apply the same criterion to other families as they become available. For example, a future Mermaid class or state frontend should reuse the corresponding family and prove equivalent facts on paired inputs. Coverage of each diagram type requires its own frontend and fixtures.

## BPMN XML input

Adopt BPMN 2.0 XML as the next planned process notation from the Kroki review.
Give BPMN its own typed process family and frontend. Process IDs, events, tasks,
gateways and sequence flows belong to the semantic model. BPMN DI supplies
optional authored views with bounds and routed edges. Start with analysis of
the same process with and without DI, then render the authored plane. Track
scope and evidence in the [BPMN matrix](compatibility/bpmn.md).
