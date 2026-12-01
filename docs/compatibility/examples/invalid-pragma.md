# Incomplete pragma

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The incomplete pragma produces a located coverage diagnostic. The following message survives in the partial block.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/invalid-pragma/input.puml)

```plantuml
@startuml
!pragma
A -> B: hello
@enduml
```

## Diagrs output

**Block 1 · Partial preview** (`sequence` layout)

![Incomplete pragma, block 1](invalid-pragma-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `Unsupported` at `input.puml:10..17`. Unsupported or unrecognized sequence command. Authored command `!pragma`.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.sequence` and 1 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Partial"
}
```

### Block 1 diagnostic locations

```json
[
  {
    "kind": "Unsupported",
    "command": "!pragma",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

### Surviving message

```json
[
  {
    "source": "A",
    "target": "B",
    "label": "hello"
  }
]
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/invalid-pragma/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 rejected at oracle line 1. Syntax Error? (Assumed diagram type: sequence)
