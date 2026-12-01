# Hidden and directed component edge

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The syntax retains the hidden modifier and rightward direction hint. The hidden relation stays queryable in the structural model.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/hidden-edge/input.puml)

```plantuml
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

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Hidden and directed component edge, block 1](hidden-edge-block-1.svg)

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

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/hidden-edge/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
