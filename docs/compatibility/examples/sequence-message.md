# Message-only sequence

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

One message creates two implicit participants. The parsed arrow and its expanded byte range are available alongside the directed model message. The default participant cards repeat below the interaction.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/sequence-message/input.puml)

```text
@startuml
Client -> Billing : pay
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Message-only sequence, block 1](sequence-message-block-1-upstream.svg)](sequence-message-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Message-only sequence, block 1](sequence-message-block-1.svg)](sequence-message-block-1.svg)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "Client",
      "fill": "#1e2a39"
    },
    {
      "text": "Client",
      "fill": "#1e2a39"
    },
    {
      "text": "Billing",
      "fill": "#1e2a39"
    },
    {
      "text": "Billing",
      "fill": "#1e2a39"
    },
    {
      "text": "pay",
      "fill": "#1e2a39"
    }
  ]
}
```

</details>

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

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/sequence-message/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
