# PlantUML sequence dividers and participant boxes

The previews use original synthetic inputs. The Java SVGs use the
[digest-pinned PlantUML 1.2026.2 JAR](../../../tests/plantuml-baseline/README.md)
with `-nometadata`. Teoz variants add `!pragma teoz true` immediately below
`@startuml`. Compare relative order and containment across renderers.

| Input | Mode | diagrs | Java |
|---|---|---|---|
| [Double equals](../../../tests/pipeline-consumer/fixtures/compatibility/sequence-input-gaps/divider.puml) | Conventional | [SVG](divider.svg) | [SVG](divider-java.svg) |
| [Triple equals](../../../tests/pipeline-consumer/fixtures/compatibility/sequence-input-gaps/divider-triple.puml) | Teoz | [SVG](divider-triple.svg) | [SVG](divider-triple-java.svg) |
| [Nested boxes and compact close](../../../tests/pipeline-consumer/fixtures/compatibility/sequence-input-gaps/box-runs.puml) | Conventional | [SVG](box-runs.svg) | [SVG](box-runs-java.svg) |
| [Nested boxes and compact close](../../../tests/pipeline-consumer/fixtures/compatibility/sequence-input-gaps/box-runs.puml) | Teoz | [SVG](box-nesting.svg) | [SVG](box-nesting-java.svg) |
| [Repeated alias in a second box](../../../tests/pipeline-consumer/fixtures/compatibility/sequence-input-gaps/redeclaration-membership.puml) | Conventional | [SVG](redeclaration.svg) | [SVG](redeclaration-java.svg) |

The two divider forms reserve a row between the messages. With triple equals,
each additional equals sign becomes part of the authored label. Creole treats
the leading sign as a heading marker, leaving the trailing sign visible.
Conventional layout paints three runs for the two boxes in the example, since
the outer box's direct members straddle the inner box. Teoz places the inner
frame and its title inside the outer frame. The repeated alias renders to the
right of the other lanes, moves to the second box and retains its original
actor glyph and label.

Run the model, geometry and portable inspection assertions from the repository root.

```sh
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer \
  --features sequence-render --test sequence --test sequence_render --test portable_inspection
```
