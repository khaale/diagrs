# PlantUML compact Sequence side notes

Verified by `close-plantuml-sequence-statement-gaps` against Java PlantUML
1.2026.2 (`bb8550d`). [Pinned JAR and SHA-256](../../tests/plantuml-baseline/README.md)

| Synthetic input | Pinned Java SVG observation |
|---|---|
| `noteleft #PaleGreen` after a solid message | The green note appears left of the request. The second line retains its relative indent and literal `\n`. The arrow-like third line appears inside the note. The reply occupies a later row. |
| `noteright #LightBlue` after a dashed reply | The blue note appears right of the reply and above the next message. The comment splice and continued physical line produce “Ledger checked” and “Mark water proof”. The first line retains its two en spaces, and the second retains its four ASCII spaces. |
| Uncolored `noteleft` after `Owl --` | The default-colored note appears left of the earlier message. The note body spans five rows. It preserves leading and trailing blanks and the blank before the comments. The blank line inside the block comment is omitted. |
| The first pair of messages with the note removed | Both message labels appear. The three note rows are absent. |
| Misspelled opener or `endhnote` closer | Java exits with a syntax error. Diagrs reports the misspelled command or the unclosed note at its authored header. The following valid block remains inspectable and renderable. |

The supported compact forms are multiline, with an optional space-separated
color and either `endnote` or `end note`. The note uses the same Sequence
presentation and host-event identity as the spaced side-note form. The body
retains separate source ranges for physical lines, including disjoint
contributions to a continued line. Shared parsing retains the ordinary
interpretation of note keywords within existing text blocks and as
participant names. Compact inline forms and compact forms with explicit
participant targets, stereotypes, or URLs are outside this coverage.

[Independent synthetic input](../../tests/plantuml-baseline/cases/sequence-statement-gaps/input.puml) ·
[Java verdicts and visible labels](../../tests/plantuml-baseline/cases/sequence-statement-gaps/expected.json) ·
[Diagrs model, origins, and scene assertions](../../tests/pipeline-consumer/tests/plantuml_annotations.rs)

```sh
uv run tests/plantuml-baseline/check.py --jar "$plantuml_jar" oracle sequence-statement-gaps
java -DPLANTUML_SECURITY_PROFILE=SANDBOX -jar "$plantuml_jar" -pipe -tsvg -charset UTF-8 -nometadata \
  < tests/plantuml-baseline/cases/sequence-statement-gaps/input.puml
CARGO_INCREMENTAL=0 cargo test -p pipeline-consumer \
  --features render,sequence-render,uml-render,activity-render --test plantuml_annotations \
  compact_sequence_side_notes
```
