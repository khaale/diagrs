# Three independent sequence blocks

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

One document contains three delimited sequence diagrams. Analysis returns three blocks in source order with distinct participant inventories.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/multi-block/input.puml)

```text
@startuml
A -> B: one
@enduml
@startuml
B -> C: two
@enduml
@startuml
C -> A: three
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Three independent sequence blocks, block 1](multi-block-block-1-upstream.svg)](multi-block-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Three independent sequence blocks, block 1](multi-block-block-1.svg)](multi-block-block-1.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Three independent sequence blocks, block 2](multi-block-block-2-upstream.svg)](multi-block-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Three independent sequence blocks, block 2](multi-block-block-2.svg)](multi-block-block-2.svg)

### Block 3

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Three independent sequence blocks, block 3](multi-block-block-3-upstream.svg)](multi-block-block-3-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Three independent sequence blocks, block 3](multi-block-block-3.svg)](multi-block-block-3.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

- Block 3 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
3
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
  "diagnostics": []
}
```

### Block 3 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Block 1 participants and message

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/multi-block/expected.json)

```json
{
  "model": {
    "participants": {
      "A": {
        "name": "A"
      },
      "B": {
        "name": "B"
      }
    },
    "participant_count": 2,
    "messages": [
      {
        "source": "A",
        "target": "B",
        "label": "one"
      }
    ]
  }
}
```

### Block 2 participants and message

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/multi-block/expected.json)

```json
{
  "model": {
    "participants": {
      "B": {
        "name": "B"
      },
      "C": {
        "name": "C"
      }
    },
    "participant_count": 2,
    "messages": [
      {
        "source": "B",
        "target": "C",
        "label": "two"
      }
    ]
  }
}
```

### Block 3 participants and message

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/multi-block/expected.json)

```json
{
  "model": {
    "participants": {
      "C": {
        "name": "C"
      },
      "A": {
        "name": "A"
      }
    },
    "participant_count": 2,
    "messages": [
      {
        "source": "C",
        "target": "A",
        "label": "three"
      }
    ]
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/multi-block/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
- Block 2 accepted as `SEQUENCE`.
- Block 3 accepted as `SEQUENCE`.
