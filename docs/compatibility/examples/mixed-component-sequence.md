# Mixed component and sequence blocks

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Each block resolves the alias Shared independently. It refers to Catalog in the structural block and Caller in the sequence block.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/mixed-component-sequence/input.puml)

```text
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

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Mixed component and sequence blocks, block 1](mixed-component-sequence-block-1-upstream-elk.svg)](mixed-component-sequence-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Mixed component and sequence blocks, block 1](mixed-component-sequence-block-1.svg)](mixed-component-sequence-block-1.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Mixed component and sequence blocks, block 1](mixed-component-sequence-block-1-upstream.svg)](mixed-component-sequence-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Mixed component and sequence blocks, block 2](mixed-component-sequence-block-2-upstream.svg)](mixed-component-sequence-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Mixed component and sequence blocks, block 2](mixed-component-sequence-block-2.svg)](mixed-component-sequence-block-2.svg)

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

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/mixed-component-sequence/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
- Block 2 accepted as `SEQUENCE`.
