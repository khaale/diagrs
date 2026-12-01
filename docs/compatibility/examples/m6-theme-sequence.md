# Built-in light theme for sequences

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The alternative has an operator tab, a separate guard and a dashed branch separator. Authorization and both returns attach to the active Payment API. Participant cards repeat at the bottom, and SVG and PNG share the same scene.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-theme-sequence/input.puml)

```text
@startuml
participant "Customer portal" as Portal
participant "Payment API" as API
Portal -> API ++ : authorize payment
alt approved
  API --> Portal : confirmation
else declined
  API --> Portal : try another card
end
deactivate API
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Built-in light theme for sequences, block 1](m6-theme-sequence-block-1-upstream.svg)](m6-theme-sequence-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Built-in light theme for sequences, block 1](m6-theme-sequence-block-1.svg)](m6-theme-sequence-block-1.svg)

[PNG export](m6-theme-sequence-block-1.png)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Default-deny input requires no resolver call

```json
[]
```

### Reviewed inventory

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/m6-theme-sequence/expected.json)

```json
{
  "participants": {
    "API": {
      "name": "Payment API"
    },
    "Portal": {
      "name": "Customer portal"
    }
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-theme-sequence/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
