# Mixed component and sequence blocks

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Each block resolves the alias Shared independently. It refers to Catalog in the structural block and Caller in the sequence block.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/mixed-component-sequence/input.puml)

```plantuml
@startuml
component "Catalog" as Shared
component "Store" as Store
Shared --> Store : reads
@enduml
@startuml
participant "Caller" as Shared
Shared -> Store : reads
@enduml
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Mixed component and sequence blocks, block 1](mixed-component-sequence-block-1.svg)

**Block 2 · Preview** (`sequence` layout)

![Mixed component and sequence blocks, block 2](mixed-component-sequence-block-2.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
2
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Block 2 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Structural alias

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/mixed-component-sequence/expected.json)

```json
"Shared"
```

### Structural display name

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/mixed-component-sequence/expected.json)

```json
"Catalog"
```

### Family of the first block

```json
"diagrs.structural"
```

### Family of the second block

```json
"diagrs.sequence"
```

### Sequence alias and message

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/mixed-component-sequence/expected.json)

```json
{
  "model": {
    "participants": {
      "Shared": {
        "name": "Caller"
      },
      "Store": {
        "name": "Store"
      }
    },
    "messages": [
      {
        "source": "Shared",
        "target": "Store",
        "label": "reads"
      }
    ]
  }
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/mixed-component-sequence/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
- Block 2 accepted as `SEQUENCE`.
