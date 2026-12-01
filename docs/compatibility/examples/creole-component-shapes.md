# Creole headings and lists in component shapes

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A component anchors typed use-case and deployment-node shapes. Headings, nested lists, a titled rule and an underlined relation use the existing structural text path.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/component-shapes.puml)

```text
@startuml
component "**Dispatcher**" as C
usecase UC1 as "
= Extra-large heading
Normal heading text
== Large heading
=== Medium heading
==== Small heading"
node Deployment [
* Marker One
** Marker Inner
..Rule Title..
]
C --> UC1 : <u>legacy</u>
C --> Deployment
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Creole headings and lists in component shapes, block 1](creole-component-shapes-block-1-upstream-elk.svg)](creole-component-shapes-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Creole headings and lists in component shapes, block 1](creole-component-shapes-block-1.svg)](creole-component-shapes-block-1.svg)

[PNG export](creole-component-shapes-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Creole headings and lists in component shapes, block 1](creole-component-shapes-block-1-upstream.svg)](creole-component-shapes-block-1-upstream.svg)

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
[]
```

</details>
