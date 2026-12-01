# Local include and procedure invocation

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A relative include provides a procedure. With both grants enabled the procedure creates the aliased component and records its call site, definition and include chain.

## Input

Enabled input grants are `local_files`, `macros_and_procedures`.

[`input.puml`](../../../tests/plantuml-baseline/cases/local-include/input.puml)

```plantuml
@startuml
!include defs.iuml
$endpoint(BILL)
component "Шлюз" as GW
GW --> BILL : запрос
@enduml
```

[`defs.iuml`](../../../tests/plantuml-baseline/cases/local-include/defs.iuml)

```plantuml
!procedure $endpoint($id)
component "Биллинг" as $id
!endprocedure
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Local include and procedure invocation, block 1](local-include-block-1.svg)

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

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/local-include/expected.json)

```json
{
  "expansion": {
    "components": {
      "BILL": {
        "invocation": {
          "file": "input.puml",
          "start_byte": 29,
          "end_byte": 44
        },
        "definition": {
          "file": "defs.iuml",
          "start_byte": 26,
          "end_byte": 59
        },
        "include_chain": [
          {
            "file": "input.puml",
            "start_byte": 10,
            "end_byte": 28
          }
        ]
      }
    }
  },
  "model": {
    "components": {
      "BILL": {
        "count": 1,
        "name": "Биллинг"
      },
      "GW": {
        "count": 1,
        "name": "Шлюз"
      }
    },
    "edges": {
      "GW -> BILL": {
        "source": "GW",
        "target": "BILL",
        "label": "запрос"
      }
    }
  }
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/local-include/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
