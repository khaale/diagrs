# Message-only sequence

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

One message creates two implicit participants. The parsed arrow and its expanded byte range are available alongside the directed model message.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/sequence-message/input.puml)

```plantuml
@startuml
Client -> Billing : pay
@enduml
```

## Diagrs output

**Block 1 · Preview** (`sequence` layout)

![Message-only sequence, block 1](sequence-message-block-1.svg)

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

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/sequence-message/expected.json)

```json
{
  "model": {
    "participants": {
      "Client": {
        "name": "Client"
      },
      "Billing": {
        "name": "Billing"
      }
    },
    "messages": [
      {
        "source": "Client",
        "target": "Billing",
        "label": "pay"
      }
    ]
  }
}
```

### Parsed arrow

```json
[
  {
    "token": "->",
    "expanded_bytes": [
      7,
      9
    ],
    "source_span": {
      "file": "input.puml",
      "start_byte": 10
    }
  }
]
```

### Implicit participant identities

```json
[
  "Client",
  "Billing"
]
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/sequence-message/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
