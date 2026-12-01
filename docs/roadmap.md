# Implementation roadmap

The proposed first deliverable is a Rust library that reads an existing PlantUML component diagram and exposes enough information for an architecture repository to check its component catalog. The same diagram then exercises layout and export. Sequence diagrams provide a second family with different semantics. The [architecture](architecture.md) defines the representation contracts. The [frontend evaluation](reference-audit.md) records the current evidence for reuse.

## OpenSpec change proposals

| Milestone | Change | Implementation dependency |
|---|---|---|
| 1 | [PlantUML compatibility baseline](../openspec/changes/establish-plantuml-baseline/proposal.md) | First change |
| 2 | [Component analysis](../openspec/changes/analyze-plantuml-components/proposal.md) | Baseline and parser reuse decision |
| 3 | [Component layout and export](../openspec/changes/render-component-diagrams/proposal.md) | Component analysis |
| 4 | [Sequence analysis and rendering](../openspec/changes/support-plantuml-sequences/proposal.md) | Analysis uses the source API from milestone 2. Rendering also uses the scene and exporters from milestone 3. |
| 5 | [PlantUML conformance coverage](../openspec/changes/expand-plantuml-conformance/proposal.md) | Corpus work starts after milestone 1. Release claims use evidence from the implemented families. |
| Optional | [Mermaid sequence frontend](../openspec/changes/add-mermaid-sequence-frontend/proposal.md) | Shared sequence model and rendering from milestone 4 |

## Milestones

The [target module architecture](module-architecture.md) specifies where each deliverable lives. Milestone 2 introduces the analysis packages. Milestone 3 adds graphics contracts, structural presentation, graph placement and output adapters. Milestone 4 adds the sequence family and its layout engine.

| Milestone | Work | Completion criterion |
|---|---|---|
| 1. Establish the compatibility baseline | Choose the target Java PlantUML release. Promote a small set of reproducible cases into the project with their includes, provenance and independently reviewed JSON expectations. Use the existing parser evaluation to decide which parts to reuse, adapt or implement. | From a clean checkout, the same inputs reproduce the expected Java acceptance or rejection. The fixtures specify the semantic facts that exposed the candidate gaps, including nested packages, a hidden directional link and the origin of a macro-generated component. |
| 2. Deliver component analysis | Implement the PlantUML input path through preprocessing, source mapping, public AST and the structural model for the first cases. Expose element enumeration, resolved endpoints, containment and diagnostics. | A caller reads an unchanged diagram with nested packages and a locally included procedure, enumerates each component once, and checks aliases against a sample catalog. A missing match points to the originating source. An unsupported command makes the inventory visibly partial. |
| 3. Render the same component diagram | Build its implicit view, resolve styles, measure labels and pass the compound graph to a layout adapter. Generate a scene and export SVG and PNG. Evaluate ELK on the port and cross-container fixtures before selecting the default graph engine. | A labeled edge connects the intended ports across package boundaries. A hidden directional edge influences placement and contributes no visible stroke. A long label has the same line breaks in SVG and PNG. |
| 4. Deliver PlantUML sequence analysis and rendering | Lower sequence syntax into the family model and implement sequence layout using the shared text, scene and export stages. Cover branches, activation intervals, external endpoints and parallel messages. | On an upstream example and a small branch fixture, a caller can enumerate participants and query messages by branch in source order. The scene preserves activation intervals and parallel message placement. |
| 5. Expand PlantUML dialect coverage | Grow the conformance suite by family and language feature against the pinned Java release. Include multi-diagram files, standard library and C4 macros, styles, errors and real project inputs. Prioritize new families using the diagrams consumers need. | Each release identifies the tested families and constructs, known gaps, and results for unchanged documents. A drop-in compatibility claim names its version and scope and requires the acceptance and semantic checks for that scope to pass. |

Milestones 3 and 4 can overlap once component analysis establishes the frontend and source contracts. Sequence analysis can proceed while graph layout is under development. Sequence rendering can reuse the scene and exporters delivered in milestone 3. Compatibility checks run from milestone 1 onward.

Milestone 1 also exercises the semantic comparison from a clean checkout with a deliberately missing fact. Milestone 4 owns routing unchanged PlantUML sequence source through the public frontend. Milestone 5 delivers the C4 person/container/relationship query with authored call sites and demonstrates a previously failing Java-valid case passing on unchanged input. If C4 already passes at the start of milestone 5, use another verified gap for that before/after comparison.

**Graph engine selection in milestone 3.** Test the Rust ELK Layered adapter on nested packages with a labeled cross-boundary edge, explicit port sides and the hidden directional link. Check endpoint identity, port boundaries, label clearance and the requested relative order on a satisfiable example. Use Graphviz `dot` for comparison if a case fails, then decide whether to fix the adapter or support a second backend. Milestone 4 delivers a dedicated sequence engine. Its acceptance cases exercise event order, same-row parallel messages and enclosing fragments. [Layout responsibilities](architecture.md#layout-and-output)

**Engine replacement in milestones 3 and 4.** For each family, lay out the same view through the public API with a built-in engine and with a small caller-supplied test engine. Verify that changing a supported spacing option changes the corresponding geometry, that a per-call override takes precedence for that call only, and that both layouts retain view identities and can use the same SVG exporter.

## Extension to a second notation

Once the PlantUML sequence model works, a narrow Mermaid sequence frontend would test the input extension point. A pair of equivalent diagrams should pass the same participant, message and branch assertions, produce notation-specific source spans, and use the same sequence layout and exporters. This is an optional milestone alongside broader PlantUML coverage. Its timing depends on demand for a second notation.
