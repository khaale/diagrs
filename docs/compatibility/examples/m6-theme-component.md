# Built-in light theme for components

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Nested packages show hierarchy and ELK layers the components from top to bottom. Relation labels sit beside the routes on a transparent background. The same scene is exported as SVG and PNG.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-theme-component/input.puml)

```text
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

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Built-in light theme for components, block 1](m6-theme-component-block-1-upstream-elk.svg)](m6-theme-component-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Built-in light theme for components, block 1](m6-theme-component-block-1.svg)](m6-theme-component-block-1.svg)

[PNG export](m6-theme-component-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Built-in light theme for components, block 1](m6-theme-component-block-1-upstream.svg)](m6-theme-component-block-1-upstream.svg)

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

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-theme-component/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
