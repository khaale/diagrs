# Local theme with bounded preprocessing

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A local theme evaluates a condition and includes styles and a sprite definition. The 3 × 3 pictogram appears inline beside Payment API. The analysis retains the sources of the winning properties and sprite.

## Input

Enabled input grants are `local_files`, `functions_and_expressions`, `conditionals`.

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-local-theme/input.puml)

```text
@startuml
!theme billing from ./
component "Payment API <$mark>" as API
component Ledger
API --> Ledger : **record**
@enduml
```

[`puml-theme-billing.puml`](../../../tests/plantuml-baseline/cases/m6-local-theme/puml-theme-billing.puml)

```text
!$enabled = %not(%variable_exists("$billingDisabled"))
!if $enabled
  !include themes/detail.iuml
!else
  skinparam componentBackgroundColor #ff0000
!endif
```

[`themes/detail.iuml`](../../../tests/plantuml-baseline/cases/m6-local-theme/themes/detail.iuml)

```text
!$fill = "#d6ebfb"
skinparam componentBackgroundColor $fill
sprite $mark {
F0F
0F0
F0F
}
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Local theme with bounded preprocessing, block 1](m6-local-theme-block-1-upstream-elk.svg)](m6-local-theme-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Local theme with bounded preprocessing, block 1](m6-local-theme-block-1.svg)](m6-local-theme-block-1.svg)

[PNG export](m6-local-theme-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "Payment API ",
      "fill": "#1e2a39"
    },
    {
      "text": "Ledger",
      "fill": "#1e2a39"
    },
    {
      "text": "record",
      "fill": "#1e2a39"
    }
  ],
  "path_fills": [
    "#1e2a39"
  ]
}
```

</details>

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Local theme with bounded preprocessing, block 1](m6-local-theme-block-1-upstream.svg)](m6-local-theme-block-1-upstream.svg)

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

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-local-theme/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
