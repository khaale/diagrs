# C4 structural definitions

These MIT-licensed snapshots contain selected source lines from the
[C4-PlantUML 2.13.0 release](https://github.com/plantuml-stdlib/C4-PlantUML/tree/release/v2.13.0)
bundled by Java PlantUML 1.2026.2. The retained upstream lines are copied byte for byte
from `Stdlib.getPumlResource("c4/<name>")` in the pinned JAR. Omitted lines
are blank through the last retained line, preserving upstream line numbers.
The bounded presentation projections are appended after those lines.

| Resource | Retained upstream lines | Scope |
|---|---|---|
| `C4/C4_Container` | 1, 11–13, 19–21, 71–73, 83–85 | Transitive include, default internal and external container colors, `Container` and `Container_Ext` |
| `C4/C4_Context` | 1, 11–13, 108, 114, 163–181 | Transitive include, default person colors and settings, `$getPerson` and `Person` |
| `C4/C4` | 58, 60–61, 122, 124, 126, 146–147, 171, 185–187, 201–205, 310–432, 623–628, 643–669, 687–696, 1137–1243, 1249–1255, 1276–1312, 1380–1389, 1727–1770, 1779–1781 | Scalar defaults, rectangle and arrow appearance, original element, stereotype, label and relationship helpers including `Rel`, and the mask helpers used by ordered element tags |

The frontend evaluates the retained procedure and function bodies, including
the default person shape branch. Java and diagrs expansion produce these
three structural commands for the [unchanged acceptance case](../../../../../tests/plantuml-baseline/cases/c4-container/input.puml):

```plantuml
rectangle "<$person>\n== User" <<person>> as U
rectangle "== API\n//<size:12>[Rust]</size>//" <<container>> as Api
U -->> Api : **calls**
```

The structural AST retains that command text. The model exposes the rectangle
heading as its title and the arrow's bold text as the relationship label.
Definition navigation uses these snapshots. Call navigation uses the
original user's file.

The appended rectangle `skinparam` blocks retain the visible color properties
emitted by `UpdateElementStyle` at line 52 of `C4_Context` and lines 33–34 of
`C4_Container`. They use the original color variables. The upstream function
creates additional shape, corner and legend settings outside this snapshot.

Line 84 of `C4_Context` registers `sprite $person #c4#c4_context:person`.
The appended sprite is the same 48 × 48 16-level mask as a brace-delimited
sprite. To obtain it from the pinned JAR, read
`Stdlib.retrieve("c4").readSprite("c4_context:person")` and unpack the
`StdlibSprite` data. Each byte packs two vertically adjacent pixels, with the
high nibble for the even row. The same [MIT license](LICENSE) covers the mask.

The verified scope covers default person, internal container and external
container rectangles and labeled arrows. See the [rendering evidence and
limits](../../../../../docs/compatibility/plantuml.md#c4-container-scope) and
the [M5 conformance evidence](../../../../../docs/compatibility/plantuml-m5.md).
