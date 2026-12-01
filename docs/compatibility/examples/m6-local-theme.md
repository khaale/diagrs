# Local theme with bounded preprocessing

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A local theme evaluates a condition, includes its styles and an inline sprite, and retains the source of each winning property and resource.

## Input

Enabled input grants are `local_files`, `functions_and_expressions`, `conditionals`.

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-local-theme/input.puml)

```plantuml
@startuml
!theme billing from ./
component "Payment API <$mark>" as API
component Ledger
API --> Ledger : **record**
@enduml
```

[`puml-theme-billing.puml`](../../../tests/plantuml-baseline/cases/m6-local-theme/puml-theme-billing.puml)

```plantuml
!$enabled = %not(%variable_exists("$billingDisabled"))
!if $enabled
  !include themes/detail.iuml
!else
  skinparam componentBackgroundColor #ff0000
!endif
```

[`themes/detail.iuml`](../../../tests/plantuml-baseline/cases/m6-local-theme/themes/detail.iuml)

```plantuml
!$fill = "#d6ebfb"
skinparam componentBackgroundColor $fill
sprite $mark {
F0F
0F0
F0F
}
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Local theme with bounded preprocessing, block 1](m6-local-theme-block-1.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Theme and relative include requests

```json
[
  {
    "local_file": "puml-theme-billing.puml"
  },
  {
    "local_file": "themes/detail.iuml"
  }
]
```

### Conditional branch styles both components

```json
{
  "API": {
    "fill": {
      "value": [
        214,
        235,
        251
      ],
      "source_span": {
        "file": "themes/detail.iuml"
      }
    }
  },
  "Ledger": {
    "fill": {
      "value": [
        214,
        235,
        251
      ]
    }
  }
}
```

### Located sprite definition and include chain

```json
[
  {
    "name": "mark",
    "data": "F0F\n0F0\nF0F",
    "source_span": {
      "file": "themes/detail.iuml"
    },
    "include_chain": [
      {
        "file": "input.puml"
      },
      {
        "file": "puml-theme-billing.puml"
      }
    ]
  }
]
```

### Reference to the sprite

```json
{
  "name": "mark",
  "owner": "API",
  "kind": "Sprite"
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-local-theme/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
