# Creole multiline participant label

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Headings, nested bullets and a titled rule appear in the named sequence participant.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/multiline.puml)

```text
@startuml
participant Publisher [
= Overview
* First
** Nested
..Section..
]
participant Client
Publisher -> Client : Sent
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole multiline participant label, block 1](creole-multiline-block-1-upstream.svg)](creole-multiline-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole multiline participant label, block 1](creole-multiline-block-1.svg)](creole-multiline-block-1.svg)

[PNG export](creole-multiline-block-1.png)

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
