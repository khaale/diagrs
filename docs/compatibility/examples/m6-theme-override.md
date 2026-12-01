# Override the built-in component fill

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

An inline color supplies the fill. The default border, label paint, and text metrics used for layout remain in effect.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-theme-override/input.puml)

```text
@startuml
component "Payment API" as API #d6ebfb
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Override the built-in component fill, block 1](m6-theme-override-block-1-upstream-elk.svg)](m6-theme-override-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Override the built-in component fill, block 1](m6-theme-override-block-1.svg)](m6-theme-override-block-1.svg)

[PNG export](m6-theme-override-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Override the built-in component fill, block 1](m6-theme-override-block-1-upstream.svg)](m6-theme-override-block-1-upstream.svg)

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

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/m6-theme-override/expected.json)

```json
{
  "components": {
    "API": {
      "name": "Payment API"
    }
  }
}
```

### Single explicit style property

```json
{
  "fill": {
    "source_span": {
      "file": "input.puml",
      "start_byte": 10,
      "end_byte": 48
    },
    "value": [
      214,
      235,
      251
    ]
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-theme-override/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
