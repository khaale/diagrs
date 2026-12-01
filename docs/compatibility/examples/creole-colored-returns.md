# Creole colored and parallel returns

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A Teoz checkpoint and colored reply share a row. Nested returns unwind their active calls, retain or override arrow colors, and carry styled, source-linked labels.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/colored-returns.puml)

```text
@startuml
!pragma teoz true
participant Client as A
participant Broker as B
participant Worker as C
participant Monitor as D
B <[#0066cc]- A ++ : start
B -[#008800]> C ++ : delegate
D -> A : checkpoint
& return #magenta **Reply** [[https://example.test/guide Guide]]
return //Ready//
return **Follow-up**
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole colored and parallel returns, block 1](creole-colored-returns-block-1-upstream.svg)](creole-colored-returns-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole colored and parallel returns, block 1](creole-colored-returns-block-1.svg)](creole-colored-returns-block-1.svg)

[PNG export](creole-colored-returns-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": [
    "https://example.test/guide"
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
