# Nested component packages

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The model preserves package nesting, component aliases, a stereotype and a cross-package relation with a Cyrillic label.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/nested-packages/input.puml)

```plantuml
@startuml
package Sales {
  package Internal {
    component "Сервис заказов" as API <<service>>
  }
}
package Billing {
  component "Очередь" as Q
}
API --> Q : передаёт заказ
@enduml
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Nested component packages, block 1](nested-packages-block-1.svg)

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

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/nested-packages/expected.json)

```json
{
  "model": {
    "groups": {
      "Sales": {
        "parent": null
      },
      "Internal": {
        "parent": "Sales"
      },
      "Billing": {
        "parent": null
      }
    },
    "components": {
      "API": {
        "parent": "Internal",
        "name": "Сервис заказов",
        "stereotype": "service"
      },
      "Q": {
        "parent": "Billing",
        "name": "Очередь"
      }
    },
    "edges": {
      "API -> Q": {
        "source": "API",
        "target": "Q",
        "label": "передаёт заказ"
      }
    }
  }
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/nested-packages/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
