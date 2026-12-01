# Incomplete pragma

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The incomplete pragma produces a located coverage diagnostic. The following message survives in the partial block.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/invalid-pragma/input.puml)

```text
@startuml
!pragma
A -> B: hello
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

No image. Java PlantUML rejected the input at oracle line 1. Syntax Error? (Assumed diagram type: sequence)

**diagrs 0.1.0**

Partial preview (`sequence` layout)

[![diagrs, Incomplete pragma, block 1](invalid-pragma-block-1.svg)](invalid-pragma-block-1.svg)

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

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/invalid-pragma/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 rejected at oracle line 1. Syntax Error? (Assumed diagram type: sequence)
