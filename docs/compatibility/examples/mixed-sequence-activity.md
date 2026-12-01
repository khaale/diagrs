# Mixed document with an unsupported activity block

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The sequence block is complete. The activity block yields diagnostics and has no activity model.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/mixed-sequence-activity/input.puml)

```plantuml
@startuml
A -> B : request
@enduml
@startuml
start
:Process request;
stop
@enduml
```

## Diagrs output

**Block 1 · Preview** (`sequence` layout)

![Mixed document with an unsupported activity block, block 1](mixed-sequence-activity-block-1.svg)

**Block 2 · No preview.** Analysis returned no family model.

- `Unrecognized` at `input.puml:35..81`. Could not identify the diagram family.
- `Unrecognized` at `input.puml:45..50`. Unrecognized PlantUML command. Authored command `start`.
- `Unrecognized` at `input.puml:51..68`. Unrecognized PlantUML command. Authored command `:Process request;`.
- `Unrecognized` at `input.puml:69..73`. Unrecognized PlantUML command. Authored command `stop`.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

- Block 2 is **Partial** with no family model and 4 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
2
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Block 2 status

```json
{
  "completeness": "Partial"
}
```

### Reviewed analysis

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/mixed-sequence-activity/expected.json)

```json
{
  "model": {
    "messages": [
      {
        "source": "A",
        "target": "B",
        "label": "request"
      }
    ]
  }
}
```

### Activity family model

```json
null
```

### Located coverage diagnostic

```json
{
  "kind": "Unrecognized",
  "message": "Unrecognized PlantUML command",
  "source_span": {
    "file": "input.puml",
    "start_byte": 51,
    "end_byte": 68
  },
  "command": ":Process request;"
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/mixed-sequence-activity/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
- Block 2 accepted as `ACTIVITY`.
