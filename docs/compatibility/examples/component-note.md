# Partial component model with a note

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The note produces a coverage diagnostic. The partial model retains both components around it.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m2/unsupported.puml)

```plantuml
@startuml
component First
note right of First : Java accepts this note
component Last
@enduml
```

## Diagrs output

**Block 1 · Partial preview** (`elk` layout)

![Partial component model with a note, block 1](component-note-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `Unsupported` at `input.puml:26..70`. Recognized command outside the component subset. Authored command `note right of First : Java accepts this note`.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structural` and 1 diagnostic(s).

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

### Block 1 diagnostic locations

```json
[
  {
    "kind": "Unsupported",
    "command": "note right of First : Java accepts this note",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

### Retained inventory size

```json
2
```

### Retained components

```json
{
  "First": {
    "name": "First"
  },
  "Last": {
    "name": "Last"
  }
}
```

</details>
