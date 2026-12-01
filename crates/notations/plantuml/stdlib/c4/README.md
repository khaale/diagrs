# C4 structural definitions

These MIT-licensed snapshots contain selected source lines from the
[C4-PlantUML 2.13.0 release](https://github.com/plantuml-stdlib/C4-PlantUML/tree/release/v2.13.0)
bundled by Java PlantUML 1.2026.2. The retained lines are copied byte for byte
from `Stdlib.getPumlResource("c4/<name>")` in the pinned JAR. Omitted lines
are blank through the last retained line, preserving upstream line numbers.

| Resource | Retained upstream lines | Scope |
|---|---|---|
| `C4/C4_Container` | 1, 71–73 | Transitive include and `Container` procedure |
| `C4/C4_Context` | 1, 108, 114, 163–181 | Transitive include, default person settings, `$getPerson` and `Person` |
| `C4/C4` | 124, 146–147, 310–432, 687–696, 1137–1243, 1249–1255, 1276–1312, 1380–1389, 1727–1770, 1779–1781 | Scalar defaults and the original element, stereotype, label and relationship helpers, including the `Rel` procedure |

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

Library styling and legend initialization, sprite rendering, other library
entry points, and TIM constructs beyond the verified execution path remain
outside the supported scope. See the [MIT license](LICENSE) and
[M5 conformance evidence](../../../../../docs/compatibility/plantuml-m5.md).
