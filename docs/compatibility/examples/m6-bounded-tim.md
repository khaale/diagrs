# Supported TIM loop and unsupported built-in

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The declared loop creates two components. An unsupported built-in has a located coverage diagnostic while later commands remain queryable.

## Input

Enabled input grants are `functions_and_expressions`, `loops`.

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-bounded-tim/input.puml)

```text
@startuml
component Before
!$index = 0
!while $index < 2
  component "Generated $index"
  !$index = $index + 1
!endwhile
!$color = %upper("navy")
component After
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Supported TIM loop and unsupported built-in, block 1](m6-bounded-tim-block-1-upstream-elk.svg)](m6-bounded-tim-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Partial preview (`elk` layout)

[![diagrs, Supported TIM loop and unsupported built-in, block 1](m6-bounded-tim-block-1.svg)](m6-bounded-tim-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `Unsupported` at `input.puml:121..145`. Unsupported TIM statement or expression. Authored command `!$color = %upper("navy")`.

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Supported TIM loop and unsupported built-in, block 1](m6-bounded-tim-block-1-upstream.svg)](m6-bounded-tim-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structural` and 1 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 status

```json
{
  "completeness": "Partial"
}
```

### Unsupported expression location

```json
[
  {
    "kind": "Unsupported",
    "command": "!$color = %upper(\"navy\")",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

### Reviewed inventory

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/m6-bounded-tim/expected.json)

```json
{
  "components": {
    "Before": {
      "name": "Before"
    },
    "Generated 0": {
      "name": "Generated 0"
    },
    "Generated 1": {
      "name": "Generated 1"
    },
    "After": {
      "name": "After"
    }
  },
  "element_count": 4
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-bounded-tim/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
