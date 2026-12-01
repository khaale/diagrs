# Nested component packages

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The model preserves package nesting, component aliases, a stereotype and a cross-package relation with a Cyrillic label. Both components display UML symbols and the service stereotype appears above its title.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/nested-packages/input.puml)

```text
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

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Nested component packages, block 1](nested-packages-block-1-upstream-elk.svg)](nested-packages-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Nested component packages, block 1](nested-packages-block-1.svg)](nested-packages-block-1.svg)

[PNG export](nested-packages-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "Sales",
      "fill": "#1e2a39"
    },
    {
      "text": "Internal",
      "fill": "#1e2a39"
    },
    {
      "text": "«service»",
      "fill": "#1e2a39"
    },
    {
      "text": "Сервис заказов",
      "fill": "#1e2a39"
    },
    {
      "text": "Billing",
      "fill": "#1e2a39"
    },
    {
      "text": "Очередь",
      "fill": "#1e2a39"
    },
    {
      "text": "передаёт заказ",
      "fill": "#1e2a39"
    }
  ]
}
```

</details>

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Nested component packages, block 1](nested-packages-block-1-upstream.svg)](nested-packages-block-1-upstream.svg)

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

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/nested-packages/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
