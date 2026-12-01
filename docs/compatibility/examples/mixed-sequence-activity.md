# Mixed sequence and activity document

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The sequence request and Activity flow are independently selectable. The Activity block shows Process request between its initial and final nodes.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/mixed-sequence-activity/input.puml)

```text
@startuml
A -> B : request
@enduml
@startuml
start
:Process request;
stop
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Mixed sequence and activity document, block 1](mixed-sequence-activity-block-1-upstream.svg)](mixed-sequence-activity-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Mixed sequence and activity document, block 1](mixed-sequence-activity-block-1.svg)](mixed-sequence-activity-block-1.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Mixed sequence and activity document, block 2](mixed-sequence-activity-block-2-upstream.svg)](mixed-sequence-activity-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`activity` layout)

[![diagrs, Mixed sequence and activity document, block 2](mixed-sequence-activity-block-2.svg)](mixed-sequence-activity-block-2.svg)

[PNG export](mixed-sequence-activity-block-2.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "Process request",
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

- Block 2 is **Complete** with `diagrs.activity` and 0 diagnostic(s).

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
  "completeness": "Complete",
  "family": "diagrs.activity",
  "diagnostics": []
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

### Reviewed Activity actions

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/mixed-sequence-activity/expected.json)

```json
{
  "actions": [
    "Process request"
  ]
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/mixed-sequence-activity/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
- Block 2 accepted as `ACTIVITY`.
