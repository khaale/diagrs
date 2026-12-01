# Timing changes and messages

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Client uses robust state levels and Server uses a concise band. The request travels between the two lifelines at their shared tick 10.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/timing-events/input.puml)

```text
@startuml
robust "Client" as C
concise "Server" as S
@0
C is Idle
S is Ready
@10
C is Waiting
C -> S : request
@20
S is Busy
C is Done
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Timing changes and messages, block 1](timing-events-block-1-upstream.svg)](timing-events-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`timing` layout)

[![diagrs, Timing changes and messages, block 1](timing-events-block-1.svg)](timing-events-block-1.svg)

[PNG export](timing-events-block-1.png)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.timing` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Typed family

```json
"diagrs.timing"
```

### Block 1 completeness

```json
"Complete"
```

### Ordered lifelines

```json
[
  {
    "name": "Client",
    "alias": "C"
  },
  {
    "name": "Server",
    "alias": "S"
  }
]
```

### Shared-time message

```json
{
  "time": 10,
  "fact": {
    "kind": "message",
    "from": 0,
    "to": 1,
    "label": "request"
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/timing-events/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `TIMING`.
