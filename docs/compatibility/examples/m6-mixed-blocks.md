# Block boundaries, comments and recovery

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

An authored comment contains fake markers. A partial sequence sits between independent structural and sequence diagrams.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-mixed-blocks/input.puml)

```plantuml
' Three independent diagrams.
/'
@startuml ignored
@enduml
'/
@startuml inventory
component "Literal /' quote '/" as A /' trailing comment '/
/' leading comment '/ component B
B --> A
hide B
@enduml
@startuml invalid
participant Caller
activate
@enduml
@startuml final
participant B
B -> A : stays independent
@enduml
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Block boundaries, comments and recovery, block 1](m6-mixed-blocks-block-1.svg)

**Block 2 · Partial preview** (`sequence` layout)

![Block boundaries, comments and recovery, block 2](m6-mixed-blocks-block-2.svg)

The SVG shows the surviving model. See diagnostics below.

- `Syntax` at `input.puml:236..244`. Expected a sequence participant. Authored command `activate`.

**Block 3 · Preview** (`sequence` layout)

![Block boundaries, comments and recovery, block 3](m6-mixed-blocks-block-3.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

- Block 2 is **Partial** with `diagrs.sequence` and 1 diagnostic(s).

- Block 3 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Opened blocks

```json
3
```

### Comment with a fake opening marker

```json
"@startuml ignored"
```

### Comment after the first command

```json
"/' trailing comment '/"
```

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Quoted text retains literal delimiters

```json
"Literal /' quote '/"
```

### Hidden component remains queryable

```json
[
  "B"
]
```

### Block 2 status

```json
{
  "completeness": "Partial"
}
```

### Located malformed command

```json
[
  {
    "kind": "Syntax",
    "command": "activate",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

### Block 3 status

```json
{
  "completeness": "Complete"
}
```

### Independent message

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/m6-mixed-blocks/expected.json)

```json
{
  "messages": [
    {
      "source": "B",
      "target": "A",
      "label": "stays independent"
    }
  ]
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-mixed-blocks/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
- Block 2 rejected at oracle line 2. Syntax Error? (Assumed diagram type: sequence)
- Block 3 accepted as `SEQUENCE`.
