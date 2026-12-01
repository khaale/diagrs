# C4 container inventory

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The structural query finds User, API and the calls relation. The current preview shows these names and the arrow. The upstream diagram also shows a person pictogram, distinct blue fills, stereotype labels and the technology [Rust]. These visual details are pending.

## Input

Enabled input grants are `bundled_libraries`, `macros_and_procedures`, `functions_and_expressions`, `conditionals`, `loops`.

[`input.puml`](../../../tests/plantuml-baseline/cases/c4-container/input.puml)

```text
@startuml
!include <C4/C4_Container>
Person(U, "User")
Container(Api, "API", "Rust")
Rel(U, Api, "calls")
@enduml
```

Bundled input files are [`<stdlib>/C4/C4_Container.puml`](../../../crates/notations/plantuml/stdlib/c4/C4_Container.puml), [`<stdlib>/C4/C4_Context.puml`](../../../crates/notations/plantuml/stdlib/c4/C4_Context.puml), [`<stdlib>/C4/C4.puml`](../../../crates/notations/plantuml/stdlib/c4/C4.puml).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, C4 container inventory, block 1](c4-container-block-1-upstream.svg)](c4-container-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, C4 container inventory, block 1](c4-container-block-1.svg)](c4-container-block-1.svg)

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
  "completeness": "Complete",
  "diagnostics": []
}
```

### Reviewed analysis

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/c4-container/expected.json)

```json
{
  "expansion": {
    "includes": {
      "C4/C4_Container": {
        "kind": "standard_library",
        "source_span": {
          "file": "input.puml",
          "start_byte": 10,
          "end_byte": 36
        }
      }
    }
  },
  "model": {
    "elements": {
      "U": {
        "alias": "U",
        "name": "User",
        "role": "person",
        "count": 1,
        "source_span": {
          "file": "input.puml",
          "start_byte": 37,
          "end_byte": 54
        }
      },
      "Api": {
        "alias": "Api",
        "name": "API",
        "role": "container",
        "count": 1,
        "source_span": {
          "file": "input.puml",
          "start_byte": 55,
          "end_byte": 84
        }
      }
    },
    "edges": {
      "U -> Api": {
        "source": "U",
        "target": "Api",
        "label": "calls",
        "source_span": {
          "file": "input.puml",
          "start_byte": 85,
          "end_byte": 105
        }
      }
    }
  }
}
```

### Transitive bundled resource requests

```json
[
  {
    "bundled_library": "C4/C4_Container"
  },
  {
    "bundled_library": "C4/C4_Context"
  },
  {
    "bundled_library": "C4/C4"
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/c4-container/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
