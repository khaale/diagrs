# Creole sequence delays and returns

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Styled captions within lifeline pauses and rich dashed returns preserve nested activation unwinding and safe inline HTTPS links.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/delay-return.puml)

```text
@startuml
participant Client as A
participant Broker as B
participant Worker as C
A -> B ++ : start
B -> C : request
activate C
... Some ~~long delay~~\n<size:18>Wait</size> ...
C --> B : explicit dashed
return **worker** [[https://example.test/guide Guide]] <:innocent:>
… //retry window// …
return //broker//
return plain response
...
A --> B : subsequent
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole sequence delays and returns, block 1](creole-delay-return-block-1-upstream.svg)](creole-delay-return-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole sequence delays and returns, block 1](creole-delay-return-block-1.svg)](creole-delay-return-block-1.svg)

[PNG export](creole-delay-return-block-1.png)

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
