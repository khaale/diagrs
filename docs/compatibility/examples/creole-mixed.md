# Creole styles in a sequence message

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Nested emphasis, strike, wave, size and color, an HTTPS link and a hard break share one measured label.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/mixed.puml)

```text
@startuml
participant Alice
participant Bob
Alice -> Bob : **Bold //italic//** --strike-- ~~wave~~ <size:24><color:red>large</color></size> [[https://example.test/a?x=1&y=2 __guide__]]\nnext
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole styles in a sequence message, block 1](creole-mixed-block-1-upstream.svg)](creole-mixed-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole styles in a sequence message, block 1](creole-mixed-block-1.svg)](creole-mixed-block-1.svg)

[PNG export](creole-mixed-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": [
    "https://example.test/a?x=1&y=2"
  ]
}
```

</details>

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
1
```

### Block 1 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.sequence",
  "diagnostics": []
}
```

### Image resolver trace

```json
[]
```

</details>
