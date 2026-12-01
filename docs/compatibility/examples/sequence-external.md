# External arrows and nested lifetimes

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Four arrows cross the diagram boundary. Gateway is the only participant. The nested self-message labels and their backings clear the live activation bars. Activation start and end values are zero-based event IDs.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/sequence-external/input.puml)

```text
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

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, External arrows and nested lifetimes, block 1](sequence-external-block-1-upstream.svg)](sequence-external-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, External arrows and nested lifetimes, block 1](sequence-external-block-1.svg)](sequence-external-block-1.svg)

[PNG export](sequence-external-block-1.png)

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

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/sequence-external/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
