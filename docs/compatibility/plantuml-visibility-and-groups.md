# PlantUML visibility and grouping

The reference is the checksum-pinned PlantUML 1.2026.2 JAR from the [baseline harness](../../tests/plantuml-baseline/README.md). The inventory follows its entity visibility, portion visibility, Sequence unlinked and box commands, structural link commands, and diagram direction handling. All cases below use original, self-contained inputs.

| Acceptance case | Pinned observations |
|---|---|
| Entity selectors | Bare aliases, `hide-class` and `show-class`, wildcard identifiers, exact and wildcard stereotypes, and `@unlinked` select structural occurrences in source order. The last matching directive wins. A hidden connector still links its endpoints. A component with an attached note also counts as linked. Quoted entity selectors and bare declaration-kind words behave as literal names in the probes. Hiding an enclosing package suppresses its rendered contents. |
| Stereotype labels | Global and exact stereotype portion rules affect labels individually on Class and description leaves. A wildcard portion selector leaves labels visible. An alias or Class kind does not filter labels on the tested Class and description leaf shapes. Object applies a matching rule to all the labels on the selected object. Named portions require an already declared element in the applicable namespace. Unknown aliases used as portions, and description kinds such as `component` used as portions, produce Java errors. |
| Groups and directed edges | Class and description diagrams accept `together` with nested containers. Explicit directions govern relative placement independently of arrowheads. The final orientation command takes precedence over earlier ones. In conventional left-to-right diagrams, explicit vertical and horizontal edge directions rotate with the diagram. |
| Checkout and left-to-right holdout | The existing checkout fixture places Customer before Pay and both dependency leaves after Pay on the vertical axis in conventional and ELK renders. The conventional left-to-right holdout moves that ordering to the horizontal axis. Java ELK keeps this holdout vertical. The extend arrow points back to Pay in every variant. |
| Sequence boxes and visibility | A quoted and an unnamed colored box retain explicitly declared and implicitly introduced participants. Footbox and unlinked commands follow the last directive. A selector before `stereotype` has diagram-wide effect. Bare entity selectors, `together` and orientation are rejected by Java in Sequence. |

## Scope by family

| Family | Verified behavior and limits |
|---|---|
| Component and description shapes | Plain identifiers select aliases or unaliased names. `*` globs cover identifier and stereotype matching in entity directives. Exact stereotype portion selectors affect individual labels. Bare description kind words have no occurrence effect unless used as identifiers. The description portion grammar rejects an unresolved selector like `component`. |
| Class and Object | Class resolves entity selectors using the authored package path where there are uniquely bound classifier IDs. Class accepts a resolved simple or qualified name in a stereotype portion. At the root, alias and kind selectors leave ordinary Class labels visible. Inside a package, Java applies the class label rule globally. Object applies alias and `object` filtering as well. Class member and circle portions and unsupported classifier declarations belong to [Class and ER](../../openspec/changes/expand-plantuml-class-er-input/proposal.md). The existing synthetic classifier-kind headings are part of that presentation scope. |
| Use Case and Deployment | Use Case uses authored orientation or a vertical default. A left-pointing connector retains its arrow from the semantic source to target while ranking the authored left endpoint first in the checkout case. The view tracks nested boundary containment. Deployment exercises structural stereotype portions and `@unlinked`. Source ELK selection and the explicit call override remain available. |
| State | Entity selectors select state IDs including implicit states. With an ordinary stereotype portion directive, the tested state labels contain only the state names. Roles still participate in entity selection. Java rejects `together`. The State-specific `hide empty description` and `show empty description` commands control the empty compartment of a simple state. [State visibility evidence](plantuml-state-input.md) |
| Sequence | A box is a source-linked participant group. Footboxes and unlinked cards use diagram-wide switches. Accepted stereotype portion rules are global, including those with an alias, kind or stereotype selector. Java rejects a bare participant alias used with `hide`. |
| Activity and Timing | Ordinary stereotype portions are accepted without a visible effect in the probes. Bare entity selectors, `together` and diagram direction are rejected. |

Stereotag targets have no match in the existing declaration subset, which
has no stereotag declarations. Full tag declarations, regular-expression
variants of wildcard patterns, and the separate `remove` and `restore`
commands remain outside this verified inventory. The structural `together`
checks cover direct siblings and real containers nested inside them.
Alternative layout behavior for nested `together` blocks and exact cross-axis
ranking within one graph belongs to [conventional structural layout](../../openspec/changes/add-plantuml-classic-layout/proposal.md).
ELK reports a located preference warning when it cannot honor a directional
hint. This can leave endpoints on different ranks from the conventional Java
render. The checkout oracle additionally shows that Java ELK ignores the
left-to-right directive. The diagrs PlantUML frontend hands the authored
left-to-right preference to its selected layout engine.

In the [checkout comparison](examples/m7p-use-case.md), the native ELK
association from Customer enters the boundary from the side after a horizontal
detour. Both Java renders enter from above. Boundary entry and the extra bends
belong to compound edge routing. The conventional structural layout change
owns the comparison with the alternate adapter.

## Executable evidence

The [selector input](../../tests/pipeline-consumer/fixtures/visibility/selectors.puml)
checks overlapping alias, kind and stereotype rules and visible label counts.
The [nested Class input](../../tests/pipeline-consumer/fixtures/visibility/nested.puml)
checks ordered orientation directives, a left-facing arrow, a scoped selector
and containment. The [selector controls](../../tests/pipeline-consumer/fixtures/visibility/controls.puml) check qualified and source-ordered names, a note-linked component and a rejected bracketed Sequence selector. The [Sequence input](../../tests/pipeline-consumer/fixtures/visibility/boxes.puml)
contains both box variants and a separately rejected block. The [bounded loop
input](../../tests/pipeline-consumer/fixtures/visibility/generated.puml) checks
that generated Class and State IDs can share an authored origin and still have
independent visibility and role selection. The Rust test checks default-off permission denial
before granting the two required permissions. The test reuses the
existing [checkout input](../../tests/plantuml-baseline/cases/m7p-use-case/input.puml)
for default placement, the left-to-right holdout and a nested boundary variant.

```sh
python3 tests/plantuml-baseline/visibility.py --jar /path/to/plantuml.jar
CARGO_INCREMENTAL=0 cargo test -p pipeline-consumer --features uml-render,sequence-render --test plantuml_visibility
```

The [Java check](../../tests/plantuml-baseline/visibility.py) reads actual SVG
labels and positions. The [Rust consumer](../../tests/pipeline-consumer/tests/plantuml_visibility.rs)
checks SVG labels, model identities and source ranges, measured grouping,
placed bounds, routed endpoints and source-linked arrowheads.
