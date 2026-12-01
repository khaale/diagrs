# Activity analysis with style declarations

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The AST retains style rules and the Activity model exposes control flow. Effective action fills and rendering are outside the verified scope.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/activity-style/input.puml)

```text
@startuml
<style>
activityDiagram {
  ArrowColor #1d4ed8
  activity {
    BackgroundColor #eff6ff
    BorderColor #2563eb
    FontColor #1e3a8a
  }
  diamond {
    BackgroundColor #fef3c7
  }
  bar {
    BackgroundColor #7c2d12
  }
}
</style>

start
:Receive request;
if (ready?) then (yes)
  :Ship order;
else (no)
  :Queue retry;
endif
stop
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Activity analysis with style declarations, block 1](activity-style-block-1-upstream.svg)](activity-style-block-1-upstream.svg)

**diagrs 0.1.0**

No image. This family has no rendering pipeline.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.activity` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "family": "diagrs.activity",
  "diagnostics": []
}
```

### Parsed style rules

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/activity-style/expected.json)

```json
{
  "style_rules": {
    "activityDiagram": {
      "ArrowColor": "#1d4ed8"
    },
    "activityDiagram activity": {
      "BackgroundColor": "#eff6ff",
      "BorderColor": "#2563eb",
      "FontColor": "#1e3a8a"
    },
    "activityDiagram diamond": {
      "BackgroundColor": "#fef3c7"
    },
    "activityDiagram bar": {
      "BackgroundColor": "#7c2d12"
    }
  }
}
```

### Reviewed Activity actions

```json
{
  "actions": [
    "Receive request",
    "Ship order",
    "Queue retry"
  ]
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/activity-style/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `ACTIVITY`.
