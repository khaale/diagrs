# Creole legacy tags and recovery

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Legacy font, decoration and script tags render alongside icons, literal and crossed markup, and inspectable link targets.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/legacy.puml)

```text
@startuml
participant "Creole <:1f600:>" as A
participant "Legacy <#green:sunny:>" as B
A -> B : <font size=20 color=blue>Label</font> H<sub>2</sub>O and x<sup>2</sup>
A -> B : <u:red>under</u> <s:green>strike</s> <w:#0000FF>wave</w> <back:orange>mark</back>
A -> B : <b>wide <plain>normal</plain> wide</b> <font:monospaced>Mono</font> ""Code""
A -> B : ∞ <U+221E> &#8734; &#x221E; <#0:sunglasses:> <&wifi{scale=2,color=red}>
A -> B : ~**literal**
A -> B : **bold** and <code>**inline**</code>
A -> B : prefix **open suffix
A -> B : **bold //crossed** tail
A -> B : [[javascript:alert(1) inert]] and [[https://example.test/{Tooltip} Help]]
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole legacy tags and recovery, block 1](creole-legacy-block-1-upstream.svg)](creole-legacy-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole legacy tags and recovery, block 1](creole-legacy-block-1.svg)](creole-legacy-block-1.svg)

[PNG export](creole-legacy-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": [
    "https://example.test/"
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
