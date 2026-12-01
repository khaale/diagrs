# Style declarations in an unsupported activity diagram

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The AST retains the reviewed style rules. The activity model and effective action fills are absent.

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

[![Java PlantUML, Style declarations in an unsupported activity diagram, block 1](activity-style-block-1-upstream.svg)](activity-style-block-1-upstream.svg)

**diagrs 0.1.0**

No image. Analysis returned no family model.

- `Unrecognized` at `input.puml:0..350`. Could not identify the diagram family.
- `Unrecognized` at `input.puml:244..249`. Unrecognized PlantUML command. Authored command `start`.
- `Unrecognized` at `input.puml:250..267`. Unrecognized PlantUML command. Authored command `:Receive request;`.
- `Unrecognized` at `input.puml:268..290`. Unrecognized PlantUML command. Authored command `if (ready?) then (yes)`.
- `Unrecognized` at `input.puml:293..305`. Unrecognized PlantUML command. Authored command `:Ship order;`.
- `Unsupported` at `input.puml:306..315`. Recognized command outside the component subset. Authored command `else (no)`.
- `Unrecognized` at `input.puml:318..331`. Unrecognized PlantUML command. Authored command `:Queue retry;`.
- `Unrecognized` at `input.puml:332..337`. Unrecognized PlantUML command. Authored command `endif`.
- `Unrecognized` at `input.puml:338..342`. Unrecognized PlantUML command. Authored command `stop`.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with no family model and 9 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Partial"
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

### Family model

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
    "start_byte": 250,
    "end_byte": 267
  },
  "command": ":Receive request;"
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/activity-style/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `ACTIVITY`.
