# PlantUML frontend evaluation

The [architecture](architecture.md) adopts Java PlantUML as the dialect oracle. Both Rust frontends remain candidates for targeted reuse. The tested revisions each lose information needed by a validator or layout adapter.

## Local reference checkouts

All paths below are relative to the project root and live under the ignored `references/` directory. Each checkout has its own Git metadata and a pinned revision for this evaluation.

| Checkout | Revision | Starting points |
|---|---|---|
| [PlantUML](https://github.com/plantuml/plantuml/tree/d987390101d97e7fd9d3ee5ce5de8c6af0ffe69d) | d987390 | `src/main` and `src/test`. Start in `src/test/java/nonreg/simple` for embedded diagram blocks and `nonreg/svg/PortoutInnerLinkTest.java` for a component with three ports. The Java command implementations and TIM preprocessor live under `src/main/java/net/sourceforge/plantuml`. |
| [puml](https://github.com/alliecatowo/puml/tree/e38e45dd6c790251b67d295b4053bdd2a8fe6c34) | e38e45d | `src/parser`, `src/ast`, `src/normalize`, `src/model`, `src/source.rs`, `tests/fixtures` (414 .puml files), `tests/ch07_component_parity.rs`. |
| [supramark](https://github.com/Actrium/supramark/tree/0449077151552e3b0740e490d049646f591feaf2/crates/plantuml-little) | 0449077 | `crates/plantuml-little/{src/parser,src/model,src/preproc,tests/fixtures,tests/reference_tests.rs}`. The fixtures contain 286 .puml files. Their README documents extraction from upstream Java tests, so the two corpora overlap. |
| [LikeC4](https://github.com/likec4/likec4/tree/9c5d75f87bec9df87dd0ebb6001c3e8caae9c5a4) | 9c5d75f | `packages/language-server/src/like-c4.langium`, `packages/language-server/src/model/model-builder.ts`, `packages/core/src/compute-view`, `packages/layouts/src/{graphviz,sequence}`. |
| [D2](https://github.com/d2lang/d2/tree/605575967718641cd13baa8e360462be833bef7b) | 6055759 | `d2ast`, `d2ir`, `d2compiler`, `d2graph`, `d2target`, `d2layouts/d2elklayout`. |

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
