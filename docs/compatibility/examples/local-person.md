# Local procedure named Person

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A local definition named Person expands to a rectangle with the service stereotype.

## Input

Enabled input grants are `local_files`, `macros_and_procedures`.

[`input.puml`](../../../tests/plantuml-baseline/cases/local-person/input.puml)

```plantuml
@startuml
!include defs.iuml
Person(Worker, "Batch worker")
@enduml
```

[`defs.iuml`](../../../tests/plantuml-baseline/cases/local-person/defs.iuml)

```plantuml
!unquoted procedure Person($alias, $label)
rectangle "$label" <<service>> as $alias
!endprocedure
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Local procedure named Person, block 1](local-person-block-1.svg)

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

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/local-person/expected.json)

```json
{
  "model": {
    "elements": {
      "Worker": {
        "alias": "Worker",
        "name": "Batch worker",
        "count": 1,
        "role": "service",
        "source_span": {
          "file": "input.puml",
          "start_byte": 29,
          "end_byte": 59
        }
      }
    }
  }
}
```

### Inventory size

```json
1
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/local-person/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
