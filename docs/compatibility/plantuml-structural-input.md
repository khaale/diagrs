# PlantUML structural input follow-up

The comparison target is Java PlantUML **1.2026.2** (build `bb8550d`). The
five independently authored blocks cover Class and Entity sections, Object composition,
mixed Class and Component declarations, and colored directional Component
links. [Input](../../tests/plantuml-baseline/cases/structural-input-gaps/input.puml) ·
[Pinned syntax expectations](../../tests/plantuml-baseline/cases/structural-input-gaps/expected.json)

| Input | Analysis and rendering |
|---|---|
| Class and Entity body rules made with `--`, `..`, `==` or `__` | Plain and captioned rules retain their order and authored UTF-8 ranges. Captions are centered in solid, dotted, double or thin rules. Typed rows retain their attribute or operation facts. Text such as prose and signatures with unsupported defaults remains visible as source-linked `text_row` entries. |
| Class and Object packages with hyphenated names and aliases | Package bodies retain their containment and resolve local endpoints, including declarations with the same short name in separate packages. Dotted paths resolve across packages. Use the alias for an aliased declaration and quote a qualified endpoint whose package name or alias has a hyphen. |
| `class … extends … implements …` and `interface … extends …` | Supported names and comma-separated lists lower to inheritance and realization, including forward references. An otherwise undeclared target is introduced as a class or interface as appropriate. Clause targets and derived relations link back to the authored target names. |
| Nested Object packages, free-form fields and `*--` / `--*` | Fields retain their value and origin. Colon-delimited and free-form rows also expose their authored display text. A composition points from the whole to the part, with a filled diamond at the whole and each quoted end label at its corresponding instance. |
| `allowmixing` with Class and Component declarations | The Class pipeline exposes the two element kinds, Class members and resolved associations. Components display the component glyph. The separate Component pipeline handles ordinary Component-only links. Both pipelines preserve the color and directional hint in the verified combined arrow forms. |

The supported inheritance clauses follow the declaration name and alias and
precede stereotypes and the body. The subset covers Class and abstract Class
inheritance, interface inheritance, and Class implementations of interfaces.
Unqualified clause targets belong to the declaration's package. Qualified
clause targets can name a declared child package or a path from the document
root. A later clause can supply a missing arrow endpoint. Earlier bindings
stay with the classifiers they already resolved to. Parameter defaults are display text. Declaration generics, implicit
package paths in clauses, conflicting target kinds, namespace separator
pragmas, broader mixed diagram families, map objects and additional Object
endpoint decorations are outside this inventory.

The reference uses visibility icons for applicable Class rows. Diagrs uses text
markers and its own layout, routing and spacing. Compare the vertical order of
captions and rows in Java's SVG, since it can emit the caption text after the
rows it precedes on screen. The Object comparison checks which instance carries
the diamond and each end label. The Class/Component comparison checks the
component glyph, arrowhead, labels and stroke color independently of the layout.

## Verification

The consumer checks exercise the typed model, v2 syntax and model inspection,
source ranges and source-linked scene paint. The Java baseline harness checks
the pinned JAR digest and syntax verdicts. The same source can be piped into
both CLIs to compare the SVGs. [Analysis and inspection checks](../../tests/pipeline-consumer/tests/plantuml_structural_uml.rs) ·
[Scene checks](../../tests/pipeline-consumer/tests/uml_render.rs) ·
[Java oracle harness](../../tests/plantuml-baseline/README.md)

The private portal gate rendered **211 of 305** diagrams, compared with
**197 of 305** at `b584db8`. All 197 baseline successes were retained and
all 211 successful diagrams matched their ordered batch outputs byte for byte.
Of the retained SVGs, 194 were byte-identical to the baseline. Three Class
diagrams changed because four prose rows now preserve their authored spelling
and order. All four row texts were visible in the pinned Java SVGs. Remaining
first blockers include permission-gated preprocessing, annotations and
Object endpoint decorations outside this subset.
