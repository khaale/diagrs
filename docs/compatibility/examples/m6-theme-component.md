# Built-in light theme for components

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Nested packages show hierarchy and edge labels use an opaque backing. The same scene is exported as SVG and PNG.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-theme-component/input.puml)

```plantuml
@startuml
package "Billing" {
  package "Payments" {
    component "Payment API" as API
    component "Ledger" as Ledger
    API --> Ledger : record
  }
}
component "Customer portal" as Portal
Portal --> API : authorize payment
@enduml
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Built-in light theme for components, block 1](m6-theme-component-block-1.svg)

[PNG export](m6-theme-component-block-1.png)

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

### Default-deny input requires no resolver call

```json
[]
```

### Reviewed inventory

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/m6-theme-component/expected.json)

```json
{
  "components": {
    "API": {
      "name": "Payment API"
    },
    "Ledger": {
      "name": "Ledger"
    },
    "Portal": {
      "name": "Customer portal"
    }
  }
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-theme-component/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
