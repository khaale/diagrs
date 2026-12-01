# Hidden and directed component edge

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The syntax retains the hidden modifier and rightward direction hint. The hidden relation stays queryable in the structural model.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/hidden-edge/input.puml)

```text
@startuml
<style>
componentDiagram {
  component {
    BackgroundColor #ddeeff
  }
}
</style>
component A
component B
A -[hidden]right-> B
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Hidden and directed component edge, block 1](hidden-edge-block-1-upstream-elk.svg)](hidden-edge-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Hidden and directed component edge, block 1](hidden-edge-block-1.svg)](hidden-edge-block-1.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Hidden and directed component edge, block 1](hidden-edge-block-1-upstream.svg)](hidden-edge-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Parsed hidden arrow

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/hidden-edge/expected.json)

```json
{
  "edges": {
    "A -> B": {
      "hidden": true,
      "direction_hint": "right",
      "source_span": {
        "file": "input.puml",
        "start_byte": 118,
        "end_byte": 138
      }
    }
  }
}
```

### Queryable hidden relation

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/hidden-edge/expected.json)

```json
{
  "edges": {
    "A -> B": {
      "source": "A",
      "target": "B",
      "hidden": true
    }
  }
}
```

### Resolved model direction

```json
"Right"
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/hidden-edge/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
