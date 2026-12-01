# Teoz parallel messages with directed endpoints

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Two sets of three messages share a row in the default sequence layout. The model groups the authored events and resolves three activation intervals. Event IDs are zero-based.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/sequence-teoz-0008/input.puml)

```text
@startuml
!pragma teoz true
'Issue #656 -- modified
A -> B++: Get data
& B -> C++:a\n2
& C -> D++:
B -->> A--: Data
& C -->> A--:
& D -->> C--:a\n2
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Teoz parallel messages with directed endpoints, block 1](sequence-teoz-0008-block-1-upstream.svg)](sequence-teoz-0008-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Teoz parallel messages with directed endpoints, block 1](sequence-teoz-0008-block-1.svg)](sequence-teoz-0008-block-1.svg)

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

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/sequence-teoz-0008/expected.json)

```json
{
  "model": {
    "participants": {
      "A": {
        "name": "A"
      },
      "B": {
        "name": "B"
      },
      "C": {
        "name": "C"
      },
      "D": {
        "name": "D"
      }
    },
    "messages": [
      {
        "source": "A",
        "target": "B",
        "label": "Get data",
        "activates": "B"
      },
      {
        "source": "B",
        "target": "C",
        "label": "a\n2",
        "activates": "C"
      },
      {
        "source": "C",
        "target": "D",
        "label": "",
        "activates": "D"
      },
      {
        "source": "B",
        "target": "A",
        "label": "Data",
        "deactivates": "B"
      },
      {
        "source": "C",
        "target": "A",
        "label": "",
        "deactivates": "C"
      },
      {
        "source": "D",
        "target": "C",
        "label": "a\n2",
        "deactivates": "D"
      }
    ],
    "parallel_groups": [
      [
        0,
        1,
        2
      ],
      [
        3,
        4,
        5
      ]
    ],
    "activations": [
      {
        "participant": "B",
        "start": 0,
        "end": 3,
        "depth": 0
      },
      {
        "participant": "C",
        "start": 1,
        "end": 4,
        "depth": 0
      },
      {
        "participant": "D",
        "start": 2,
        "end": 5,
        "depth": 0
      }
    ]
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/sequence-teoz-0008/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
