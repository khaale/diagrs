# Creole component, title and attached table note

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A styled component and title accompany an attached note with a table, list, tree, literal code, link and scaled PNG snapshot.

## Input

Enabled input grants are `local_files`.

[`input.puml`](../../../tests/rich-text/component.puml)

```text
@startuml
title **Release guide**
sprite $grid [3x3/16] {
F0F
0F0
F0F
}
component "Café //Gateway// <$grid> and <&heart>" as Gateway
component "Worker" as Worker
Gateway --> Worker : event --old-- **new**
note right of Gateway
  = Operations
  <#lightblue,#blue>|= Item |= Evidence |
  | <back:lightgreen>Ready</back> | one\n[[https://example.test/guide Guide]] <img:chip.png{scale=2}> |
  * Entry point
  ** Nested //call//
  * Final item
  |_ Parent
    |_ Child
  ----
  ====
  ____
  __Heavy__
  ..Reviewed..
  ==Double==
  --Single--
  <code>
    **literal** <img:forbidden.png>
  </code>
end note
legend
# First
## Inner
# Second
end legend
@enduml
```

Image snapshot [`chip.png`](../../../tests/rich-text/chip.png).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Creole component, title and attached table note, block 1](creole-component-block-1-upstream-elk.svg)](creole-component-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Creole component, title and attached table note, block 1](creole-component-block-1.svg)](creole-component-block-1.svg)

[PNG export](creole-component-block-1.png)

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

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Creole component, title and attached table note, block 1](creole-component-block-1-upstream.svg)](creole-component-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
1
```

### Block 1 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.structural",
  "diagnostics": []
}
```

### Image resolver trace

```json
[
  {
    "image": "chip.png"
  }
]
```

</details>
