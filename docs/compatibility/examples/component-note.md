# Component note and its target

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The note is placed to the right of First. The pointer identifies First while both components remain in the model.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m2/unsupported.puml)

```text
@startuml
component First
note right of First : Java accepts this note
component Last
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Component note and its target, block 1](component-note-block-1-upstream-elk.svg)](component-note-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Component note and its target, block 1](component-note-block-1.svg)](component-note-block-1.svg)

[PNG export](component-note-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Component note and its target, block 1](component-note-block-1-upstream.svg)](component-note-block-1-upstream.svg)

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
