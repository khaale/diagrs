# PlantUML frontend evaluation

The [architecture](architecture.md) adopts Java PlantUML as the dialect oracle. The initial Rust frontend probes found losses in information used by validators and layout adapters. Later references are evaluated at the level of individual capabilities and fixtures.

## Local reference checkouts

All paths below are relative to the project root and live under the ignored `references/` directory. Each checkout has its own Git metadata and a pinned revision for this evaluation.

| Checkout | Revision | Starting points |
|---|---|---|
| [PlantUML](https://github.com/plantuml/plantuml/tree/d987390101d97e7fd9d3ee5ce5de8c6af0ffe69d) | d987390 | `src/main` and `src/test`. Start in `src/test/java/nonreg/simple` for embedded diagram blocks and `nonreg/svg/PortoutInnerLinkTest.java` for a component with three ports. The Java command implementations and TIM preprocessor live under `src/main/java/net/sourceforge/plantuml`. |
| [puml](https://github.com/alliecatowo/puml/tree/e38e45dd6c790251b67d295b4053bdd2a8fe6c34) | e38e45d | `src/parser`, `src/ast`, `src/normalize`, `src/model`, `src/source.rs`, `tests/fixtures` (414 .puml files), `tests/ch07_component_parity.rs`. |
| [supramark](https://github.com/Actrium/supramark/tree/0449077151552e3b0740e490d049646f591feaf2/crates/plantuml-little) | 0449077 | `crates/plantuml-little/{src/parser,src/model,src/preproc,tests/fixtures,tests/reference_tests.rs}`. The fixtures contain 286 .puml files. Their README documents extraction from upstream Java tests, so the two corpora overlap. |
| [PlantUML_RUST](https://github.com/askidmobile/PlantUML_RUST/tree/21e907db09369e76618af1e4a43ae1db8f609cbb) | 21e907d | `tests/golden/{corpus,corpus_reference}`, `crates/plantuml-layout/src/{json,graph,mindmap}`, and `crates/plantuml-preprocessor/src/directives.rs`. |
| [LikeC4](https://github.com/likec4/likec4/tree/9c5d75f87bec9df87dd0ebb6001c3e8caae9c5a4) | 9c5d75f | `packages/language-server/src/like-c4.langium`, `packages/language-server/src/model/model-builder.ts`, `packages/core/src/compute-view`, `packages/layouts/src/{graphviz,sequence}`. |
| [D2](https://github.com/d2lang/d2/tree/605575967718641cd13baa8e360462be833bef7b) | 6055759 | `d2ast`, `d2ir`, `d2compiler`, `d2graph`, `d2target`, `d2layouts/d2elklayout`. |

### PlantUML_RUST corpus and reuse candidates

The local checkout contains 278 inputs under `tests/golden/corpus/`. Each has a paired SVG and matching source and output digests in `tests/golden/corpus_reference/metadata.json`. The reference identifies 277 renders as PlantUML 1.2026.9beta4 and leaves one version unspecified. Use the inputs as an external compatibility cohort and regenerate any promoted expectations against our pinned 1.2026.2 oracle. The checkout declares MIT or Apache-2.0. Review per-file provenance when promoting a fixture or extracting code.

- **JSON and YAML presentation.** JSON lays out separate tables connected at row anchors. YAML reuses the table engine. Use this implementation as a reference for rank spacing and aligning child tables to rows. Its YAML parser handles indentation itself. Use a maintained parser for YAML and retain the existing source-linked data model.
- **YAML parser selection.** [Saphyr Parser](https://github.com/saphyr-rs/saphyr) 0.4.1 supplies spanned YAML 1.2 events and located errors. The adapter consumes events in authored order and translates character positions to UTF-8 byte ranges. It checks nesting and body size, rejects tags, anchors, aliases and multiple documents, and keeps number lexemes without converting them. Original [YAML fixtures](../tests/plantuml-yaml/) were compared with Java PlantUML 1.2026.2. The Java YAML renderer uses plain Boolean and null text and differs on some inline collections and escape sequences.
- **Class and ER.** The grammar and focused fixtures cover spot stereotypes, generics, inheritance clauses and ER connectors. Use them to reproduce gaps in the existing Class and ER change.
- **Bounded preprocessing.** Simple and parameterized `!define` implementations provide examples for substitution boundaries. The public preprocessor returns expanded text, so preserve diagrs expansion provenance and grant checks when adapting individual rules.
- **Structural layout.** The independent Rust layered engine exposes measured input and placements with nested clusters, rank constraints and polyline edge routes. Its graph input lacks dedicated port anchors. It is a useful conventional-layout comparison after the Graphviz adapter, with separate validation for port constraints and spline fidelity.
- **Mindmap.** Its parser and tree layout with Bézier links are reference implementations for the Mindmap follow-up.

## Experiment

The sample contains 13 inputs extracted from upstream Java tests and six local cases covering nested components, sequence branches, a procedure declared in an include, C4 macros, a style with a hidden directional link, and an invalid sequence command. The local Java binary reports **1.2026.2 / bb8550d**. The upstream checkout is newer; the installed Java binary independently accepted all 13 extracted cases.

| Operation | Java-valid inputs returning success | One Java-invalid input |
|---|---:|---|
| Java `plantuml -charset UTF-8 -syntax` | 18/18 | ERROR, exit 200 |
| puml public parse, then family normalization | 10/18 | Returns a model with UnsupportedSyntax and a warning |
| plantuml-little file-aware preprocessing, then parse_with_original | 18/18 | Returns a sequence with one participant and zero events; the bad line is absent |

These counts describe the selected cases and API paths. A returned model still needs semantic assertions. The sample emphasizes sequence regressions and does not estimate overall language coverage. No candidate rendering or full upstream suite was run.

## Observations from model dumps

- **Components and containment.** Both candidates retained the API → Q dependency and its Cyrillic label. plantuml-little retained the Sales → Internal → API chain and the service stereotype. puml kept the qualified element name, but exposed only Sales and Billing in its normalized group list. Internal would need reconstruction from the name.
- **Ports.** On PortoutInnerLinkTest, plantuml-little produced the three typed ports, their owner C, and all six links. puml encoded port direction in member text such as `<<portout>>` on a generic Port.
- **Styles and hints.** The puml AST retained the style block and its model retained the background color, the hidden relation and its direction. On the same input plantuml-little's component model had two nodes, an empty links list and no stylesheet field. This finding concerns the semantic API exposed to an external consumer.
- **Includes and C4.** Both resolved the local procedure and GW → BILL, as well as U → Api in the C4 example. In the six-line C4 input plantuml-little reported source_line 825 on the first expanded entity. puml maps parse errors using the preprocessor source map, but the inspected successful parse API returns the expanded AST without that map. Neither tested path provides the proposed invocation/definition navigation contract.
- **Sequence and timing.** puml rejected two Java arrow examples, five Teoz examples, and one timing example using a style block. Failures occurred in parsing or normalization. plantuml-little returned the expected fragment start/separator/end and activation events on the local alt/else example. Further per-event checks are needed on the upstream arrow cases.

## Reproducing in this workspace

The local harness, lockfiles, input generator, inputs and raw outputs are in `references/check/`. From the project root, on this host with Java PlantUML 1.2026.2 on PATH:

```sh
python3 references/check/make_cases.py
cargo +1.99.0 build --locked --manifest-path references/check/puml/Cargo.toml
cargo +1.99.0 build --locked --manifest-path references/check/little/Cargo.toml
python3 references/check/run.py
```

Open `references/check/results/summary.tsv` for acceptance and the adjacent per-case dumps for ASTs, normalized models and diagnostics. The ignored harness is local research material. The planned compatibility suite should use selected cases with independently reviewed semantic expectations.

## M1 parser reuse decision

Use `puml` as the first source for targeted extraction of PlantUML command
parsing and preprocessing. Use `plantuml-little` as a reference for component
containment, typed ports, expanded input behavior and sequence cases. Keep
both complete crates in conformance tooling and build the production frontend
against diagrs-owned contracts.

| Evidence | `puml` at e38e45d | `plantuml-little` at 0449077 |
|---|---|---|
| Containment | The component model carries `Sales::Internal::API` and lists the top-level groups `Sales` and `Billing`. The intended parent chain needs explicit container identities captured before the package commands are flattened. Port direction is stored as member text. | The component model preserves the `Sales` → `Internal` → `API` chain. The upstream port example preserves the port kinds, owner and links. |
| Hidden direction and style | The AST carries the style block, `hidden: true` and the `right` hint. The normalized model retains the hidden edge, `Right` and the background color. | The parsed component model has A and B, an empty links list and no stylesheet field for the same source. |
| Expansion origins | The procedure yields `BILL` and `GW → BILL`. The internal preprocessor returns expanded text and a map used for diagnostic remapping. The public success paths `parse_with_pipeline_result_options` and `preprocess_with_pipeline_result_options` return the AST or text and diagnostics. The map associates a generated span with a single original span and optional diagnostic source. | File-aware preprocessing returns a string. The parser reports an expanded line for `BILL` (1) and for the first C4 entity (825 in a six-line input). The consumer needs a map from each generated command to authored file spans for the invocation, definition and include chain. |
| Recovery | The invalid sequence command survives as `UnsupportedSyntax` and produces a warning in the normalized model. Java rejects the block. The recovery node is a useful input to a per-block completeness diagnostic. | The same input returns a sequence containing Alice and zero events. The invalid command is lost, so the returned sequence cannot establish completeness. |

The five [baseline cases](../tests/plantuml-baseline/README.md) were also rerun
against the two analysis probes. Both returned success on all five, including
the rejected Java case. This is consistent with the distinction between
recovering a model and preserving its meaning. The wider audit above still
provides the coverage evidence for each pinned revision.

### Analysis-only consumer dependency evidence

The probes were separate Cargo consumers with default features disabled.
The `puml` probe used no additional features. The `plantuml-little` probe
selected `metrics-ttf-parser` to satisfy its required metrics backend and
`semantic-serde` to dump the model, with `serde_json` as a probe dependency.
The resolved normal and build graphs were captured with Cargo 1.99.0 on
`aarch64-apple-darwin` using each probe's lockfile. Checkout path prefixes
were shortened for readability.

| Probe | Resolved dependency tree and drawing boundary |
|---|---|
| `puml` 0.2.6 | The direct dependencies are flate2, serde, serde_json, winnow and yaml-rust2. The CLI's resvg, tiny-skia, image and svg2pdf are absent. The library still compiles internal layout, text measurement, scene and render modules. Its normalized model imports drawing types such as `render::graph_layout::EdgeRouting` and `scene::TextOverflowPolicy`. [Resolved tree](../tests/plantuml-baseline/evidence/puml.tree.txt) |
| `plantuml-little` 1.2026.2-5 | The graph contains `supramark-font-metrics → ttf-parser` and the native layout dependency `graphviz-anywhere`. The library also compiles its layout and SVG rendering modules. Disabling default features removes the CLI and remote fetch features, while a metrics implementation is still required. [Resolved tree](../tests/plantuml-baseline/evidence/little.tree.txt) |

From the original research workspace, reproduce the graphs with these commands.

```sh
cargo +1.99.0 tree --locked -e normal,build --manifest-path references/check/puml/Cargo.toml
cargo +1.99.0 tree --locked -e normal,build --manifest-path references/check/little/Cargo.toml
```

### Frontend boundary for M2

Evaluate extraction of `puml`'s standalone command parsing and preprocessing
logic (MIT) inside `crates/notations/plantuml/`. Adapt recognition before
normalization so authored package blocks, aliases, hidden modifiers, direction
hints and recovery nodes reach the diagrs AST. Extend or replace the
preprocessor map to carry all authored origins and use the application's
include resolver. The statement adapter should lower to the structural family
model and carry source-linked presentation data. Measurement, view realization
and layout stay with the presentation and layout packages.

Use `plantuml-little` for differential checks of containment, ports and
sequence semantics. Any later code reuse would first require extracting its
parser, preprocessor and types away from mandatory metrics and Graphviz,
then adding the missing provenance and recovery contracts. The analysis-only
consumer should depend on the frontend and family model without either
candidate's drawing pipeline.

## M2 library probe: bjornharrtell/plantuml-rs

A separate Cargo consumer exercised the local checkout of
[plantuml-rs](https://github.com/bjornharrtell/plantuml-rs/tree/de5e7eb7f6c928fceb0273983c9b506d99e8e654)
at `de5e7eb` (`plantuml-core` 0.5.7, MIT) with default features disabled.
The probe used public APIs: `split_blocks`, TIM `preprocess` with a
`MemoryResolver`, `UmlSource::from_lines`, and `create_psystem`. It downcast
the resulting diagram to the public `ClassDiagram` to inspect entities and
links. The probe did not call a render API.

| Dimension | Public API observation |
|---|---|
| Containment | `root_group().groups()` and `parent_container()` expose `Sales → Internal → API` and `Billing → Q`. The dependency connects their qualified identities. |
| Hidden direction | `Link::is_hidden_flag` preserves `hidden`. The `right` form and the variant without a direction keyword expose identical endpoints, inversion, and length. The `left` variant reverses endpoints and sets inversion. The source line still contains the original token. Recovering the typed directional hint would require interpreting that line again. |
| Includes and procedure | The supplied `defs.iuml` produces `component "Биллинг" as BILL` and the model resolves `GW → BILL`. A generated `StringLocated` carries a numeric position (1 for the body command) without a file identity, byte range, invocation site, or include chain. |
| Diagnostics | All four Java-accepted M1 fixtures produced a diagram. The invalid sequence returned a `SyntaxError` without a recovered model. Its location identifies `participant Alice`, the preceding valid command, while Java reports the invalid line. |
| Analysis build | The resolved normal and build graph excludes Graphviz and external graphics and exporters. The crate still compiles its own `export`, drawing, metric and layout modules with default features disabled. |

The probe source, raw observations and dependency tree are checked in with
the baseline evidence. To repeat the run, put
[`plantuml-core-probe.rs`](../tests/plantuml-baseline/evidence/plantuml-core-probe.rs)
in `references/check/plantuml-core/src/main.rs`, and create
`references/check/plantuml-core/Cargo.toml` with this manifest:

```toml
[package]
name = "plantuml-core-probe"
version = "0.1.0"
edition = "2021"

[dependencies]
plantuml-core = { path = "../../plantuml-rs/crates/plantuml-core", default-features = false }

[workspace]
```

From the project root, run `cargo +1.99.0 run --manifest-path
references/check/plantuml-core/Cargo.toml` and
`cargo +1.99.0 tree -e normal,build --manifest-path
references/check/plantuml-core/Cargo.toml`. See the observed
[probe output](../tests/plantuml-baseline/evidence/plantuml-core.out.txt)
and [resolved tree](../tests/plantuml-baseline/evidence/plantuml-core.tree.txt).

### Decision

Use the diagrs-owned parser and preprocessor for the M2 component subset.
Adopting `plantuml-core` behind the adapter would still require diagrs to
implement command recognition, recovery, and a provenance-aware
preprocessor. Keep the candidate as compatibility research. The M1 findings
on selective extraction from `alliecatowo/puml` and differential checks
against `plantuml-little` informed what the new frontend must preserve.
The M2 implementation uses original diagrs code. No upstream implementation
code from the three candidate parsers was copied into the workspace packages.

## Kroki as a compatibility reference

Kroki routes a text-to-image request to the implementation for the selected dialect. Its HTTP boundary and fixtures are useful references for a future diagrs distribution. Our typed family projectors remain the source of entity identities, relations and authored spans. The local sparse checkout under `references/kroki` contains the server tests and resources at `6ff217b`. [Pinned source](https://github.com/yuzutech/kroki/tree/6ff217b8be329f50d6952c8c49da6285f8c511a0) · [Kroki architecture](https://docs.kroki.io/kroki/architecture/)

| Candidate | First useful slice for diagrs |
|---|---|
| Kroki-compatible HTTP adapter | Put an optional host around the facade. Start with raw text sent to `POST /plantuml/svg` and `POST /mermaid/svg`. Test content negotiation, JSON requests and encoded GET separately. Resolve exporters through the registry and retain the host's input permissions and decompression limits. An endpoint should advertise its verified subset. [HTTP contract](https://docs.kroki.io/kroki/setup/usage/) |
| Capability and example catalog | Project each registered notation, family, exporter and tested example into the CLI, browser and gallery. Track analysis and rendering separately. Kroki publishes an example and supported outputs for each tool. [Examples](https://kroki.io/examples.html) |
| Workspace views | Allow callers to select a named view while keeping stable entity identities across views. Kroki's Structurizr adapter supports a view key and a legend output. Its tests exercise two views of the same workspace, unknown keys and style precedence. [Diagram options](https://docs.kroki.io/kroki/setup/diagram-options/) · [Adapter tests](https://github.com/yuzutech/kroki/blob/6ff217b8be329f50d6952c8c49da6285f8c511a0/server/src/test/java/io/kroki/server/service/StructurizrServiceTest.java) |
| Black-box tests | Use the request decoding and service tests as scenarios for future adapters. C4 standard-library include cases belong to the PlantUML frontend. Native upstream tools still provide the syntax and rendering oracles for each dialect. [Service tests](https://github.com/yuzutech/kroki/tree/6ff217b8be329f50d6952c8c49da6285f8c511a0/server/src/test/java/io/kroki/server/service) |

### Candidate inputs

The published catalogue gives availability. An independent study of around 13,000 GitHub projects identified Mermaid and PlantUML as the most used UML tools in its 2022 sample. GitHub also renders Mermaid in Markdown. The reviewed Kroki sources provide no current request-share ranking by dialect. The following order reflects diagrs use cases. [UML is Back. Or is it?](https://www.inf.usi.ch/lanza/PUBS/P/Rome2025a.pdf) · [GitHub diagrams](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/creating-diagrams)

1. Extend **Mermaid** alongside PlantUML. Sequence, class and state can share typed family facts. Flowcharts add a general graph use case. Paired inputs should prove equivalent facts for equivalent constructs.
2. Prioritize **Structurizr DSL** when reconciling architecture repositories. A small workspace with two views can prove that a service has the same identity and source across both. [Structurizr DSL](https://docs.structurizr.com/dsl)
3. Evaluate **Graphviz DOT** and **D2** for general graphs. DOT offers a published grammar and tests for directed graphs, subgraphs, scoped attributes and ports. Nested D2 containers and cross-container references exercise containment, labels and layout. Preserve generic nodes as graph entities until the source provides a domain role. [DOT language](https://graphviz.org/doc/info/lang.html) · [D2 containers](https://d2lang.com/tour/containers/)
4. Consider **DBML** for schema inventory when there is demand for tables, columns, keys and references. Vega-Lite and free-form drawings each require a different domain model or an explicit rendering-only contract. [Kroki format catalog](https://kroki.io/examples.html)

The HTTP adapter and candidate dialects in this review are research proposals. Their delivery status belongs in the roadmap and matrices once a scope is accepted.

BPMN XML was selected for the [planned process frontend and authored DI views](compatibility/bpmn.md). The sparse checkout also includes the Kroki BPMN companion.
