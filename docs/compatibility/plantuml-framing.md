# PlantUML framing and colored Sequence notes

Verified by `close-plantuml-framing-gaps` against Java PlantUML 1.2026.2
(`bb8550d`). [Pinned JAR and SHA-256](../../tests/plantuml-baseline/README.md)

## Synthetic comparison

| Input | Pinned Java SVG result | diagrs verification |
|---|---|---|
| [Ordered UML blocks](../../tests/pipeline-consumer/fixtures/framing/ordered.puml) | Exit 0. Sequence, Class and Sequence in order. The notes show both text lines and the blank row of the pink note and the single line of the light blue note, with the exclamation markers visible. | `@end` and `@endyml` close UML frames at their authored byte ranges. A following canonical `@enduml` is redundant. Quoted and commented occurrences retain their existing handling. |
| [Malformed frames](../../tests/pipeline-consumer/fixtures/framing/recovery.puml) | Exit 200. A welcome SVG and a syntax-error SVG precede the surviving Sequence SVG. | The uppercase closer is diagnosed inside its own block. The second block reports a missing note end. The final message remains inspectable and renders. |
| [Mixed raw bodies](../../tests/pipeline-consumer/fixtures/framing/raw.puml) | Exit 0. YAML, JSON, Files and Sequence in order. | The YAML scalar, JSON string and Files paths retain the authored markers in their raw bodies. Data keeps its dialect-specific closing delimiter. |
| [Literal note](../../tests/pipeline-consumer/fixtures/framing/literal.puml) | Exit 200 with a missing include in SANDBOX. | The directive, expression-like text, backslash and image-looking text are literal under both restrictive and explicitly granted permissions. The comment rules still apply. The inspection test checks disjoint UTF-8 byte ranges after a comment splice, and the SVG check verifies text and the pink fill. |

A multiline `note left #color` or `note right #color` can start its body
with `!!!` on the first visible line. It uses the
existing `end note` boundary and keeps the exclamation marks visible. Note
text is literal and cannot run preprocessing or resolve resources. Blank
rows retain their source positions, including after a comment. A matching UML closer or a new frame still delimits an unclosed note.
The alternate frame tokens are case-sensitive and scoped to UML. Java's
broader `@end` prefix matching is outside this inventory.

Run the Rust [inspection and permission checks](../../tests/pipeline-consumer/tests/plantuml_framing.rs)
and [CLI rendering and order check](../../crates/apps/diagrs-cli/tests/compatibility_modes.rs)
from the repository root:

```sh
CARGO_INCREMENTAL=0 cargo test -p pipeline-consumer --test plantuml_framing
CARGO_INCREMENTAL=0 cargo test -p diagrs-cli --test compatibility_modes \
  plantuml_pipe_keeps_alternate_closers
```

With the pinned JAR in `plantuml_jar`, send each fixture to Java. The
recovery and permission controls have expected exit 200.

```sh
for input in tests/pipeline-consumer/fixtures/framing/*.puml; do
  java -Djava.awt.headless=true -DPLANTUML_SECURITY_PROFILE=SANDBOX \
    -jar "$plantuml_jar" -pipe -tsvg -charset UTF-8 -nometadata \
    < "$input" > "${TMPDIR:-/tmp}/framing-$(basename "$input").svg"
  printf '%s %s\n' "$?" "$input"
done
```
