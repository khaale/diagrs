# PlantUML Class dispatch and mixed shapes

Verified by `close-plantuml-class-dispatch-gaps` against Java PlantUML
1.2026.2 (`bb8550d`). [Pinned JAR and SHA-256](../../tests/plantuml-baseline/README.md)

| Input | Analysis and rendered result |
|---|---|
| A node enclosure followed by Entity bodies and a crow’s-foot link | The block uses the Class model. The node retains its alias and encloses the typed entities. An artifact inside an ordinary Deployment node still selects Deployment. |
| A legend, alone or with object skin parameters | The Class model has no classifiers. The legend still appears in the SVG. |
| Aliased `map` bodies with `key => value` rows and directed `Map::key` links | Each map keeps distinct nonempty keys and their values in authored order, with an authored range per row. Connectors retain the qualifiers on the semantic endpoints after reversal. Colons on an ordinary right endpoint continue to introduce a label in diagrs. Diagrs draws keys and values in shared member bands and attaches links to the map boundary. Java draws separate cells and can attach links to a row. |
| `allowmixing` followed by Class and State shapes | State declarations become rounded shapes in the Class scene. A bidirectional connector keeps both heads. Standalone State diagrams still use the State model. |
| Queue and Rectangle with `allowmixing` | Queues keep their cylinder and authored fill. Rectangles can be filled leaves or enclosures. Directed links resolve to the authored alias, including Rectangle and Component enclosures. Hidden links constrain layout and stay invisible. The verified mixes also include agents, actions, databases and Object instance rows. |

V2 inspection reports shaped scopes in `packages[].enclosure` and
`enclosure_relations` with typed classifier or package endpoint references.
Classifier-to-classifier links remain in `relations`. Qualified map
connectors record `from_end.member` and `to_end.member`. Malformed map
entries and mixed leaves declared before permission produce located
diagnostics. A following valid Sequence block remains inspectable and renders.
Comment text, quoted labels and notes do not contribute family evidence.
[Original fixtures](../../tests/plantuml-baseline/cases/class-dispatch/input.puml) ·
[Java verdicts and SVG observations](../../tests/plantuml-baseline/cases/class-dispatch/expected.json)

The verified inventory covers the shapes and commands above. Map entry links
authored inside the table, arbitrary mixed-family combinations, promotion of
a same-scope alias from a classifier to an enclosure, and additional
enclosure glyph decoration remain outside this inventory.

## Replay against `bacf03b`

Each profile ran all 305 unchanged private inputs through the fixed
`graphviz-rust` structural default. Every previous success kept the same
SVG content. Ten batches per profile covered the full ordered corpus,
including failing inputs and partial SVG output. Each batch matched the
ordered singleton SVG sequence and aggregate exit status.

| Permission profile | Baseline | This change | Output SVGs across the full batch |
|---|---:|---:|---:|
| Default | 263 / 305 | 271 / 305 | 277 |
| Portal with `macros_and_procedures` and `bundled_libraries` | 272 / 305 | 281 / 305 | 287 |

All six targeted dispatch cases and both targeted mixed-declaration cases
now render under each profile. The portal grants also expose one additional
successful input.

| Remaining first blocker | Default | Portal |
|---|---:|---:|
| Macro or bundled-library permission | 16 | 0 |
| Functions and expressions permission | 0 | 1 |
| Class commands | 1 | 6 |
| Other structural commands | 4 | 4 |
| Sequence commands | 3 | 3 |
| State commands | 4 | 4 |
| Structured data syntax | 4 | 4 |
| Mindmap delimiter | 2 | 2 |

## Reproduce the public checks

```sh
uv run tests/plantuml-baseline/check.py --jar "$plantuml_jar" oracle class-dispatch
CARGO_INCREMENTAL=0 cargo test -p pipeline-consumer --features classic-layout \
  --test plantuml_structural_uml --test uml_render class_dispatch
CARGO_INCREMENTAL=0 cargo test -p diagrs-cli --test compatibility_modes \
  plantuml_pipe_keeps_class_dispatch_and_recovers_in_order
```
