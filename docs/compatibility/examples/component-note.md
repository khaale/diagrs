# Component note and its target

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A note is a presentation annotation attached to an existing component. The component inventory remains unchanged.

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

**Block 1 · Preview** (`elk` layout)

![Component note and its target, block 1](component-note-block-1.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Note and attached component

```json
[
  {
    "kind": "Note",
    "placement": "right",
    "targets": [
      "First"
    ],
    "text": "Java accepts this note"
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
