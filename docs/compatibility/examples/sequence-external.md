# External arrows and nested lifetimes

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Four arrows cross the diagram boundary. The only participant is Gateway. Activation start and end values are zero-based event IDs.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/sequence-external/input.puml)

```plantuml
@startuml
[-> Gateway : request
activate Gateway
Gateway -> Gateway ++ : nested
Gateway --> Gateway -- : done
Gateway -->] : reply
deactivate Gateway
[<- Gateway : notify left
Gateway <-] : callback
@enduml
```

## Diagrs output

**Block 1 · Preview** (`sequence` layout)

![External arrows and nested lifetimes, block 1](sequence-external-block-1.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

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

### Reviewed analysis

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/sequence-external/expected.json)

```json
{
  "model": {
    "participants": {
      "Gateway": {
        "name": "Gateway"
      }
    },
    "messages": [
      {
        "source": "external:left",
        "target": "Gateway",
        "label": "request"
      },
      {
        "source": "Gateway",
        "target": "Gateway",
        "label": "nested",
        "activates": "Gateway"
      },
      {
        "source": "Gateway",
        "target": "Gateway",
        "label": "done",
        "deactivates": "Gateway"
      },
      {
        "source": "Gateway",
        "target": "external:right",
        "label": "reply"
      },
      {
        "source": "Gateway",
        "target": "external:left",
        "label": "notify left"
      },
      {
        "source": "external:right",
        "target": "Gateway",
        "label": "callback"
      }
    ],
    "activations": [
      {
        "participant": "Gateway",
        "start": 1,
        "end": 5,
        "depth": 0
      },
      {
        "participant": "Gateway",
        "start": 2,
        "end": 3,
        "depth": 1
      }
    ]
  }
}
```

### Participant inventory size

```json
1
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/sequence-external/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
