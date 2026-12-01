# Sequence recovery after an invalid command

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The authored invalid command produces a located diagnostic. The partial model retains Alice.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/invalid-sequence/input.puml)

```plantuml
@startuml
participant Alice
this is deliberately invalid plantuml !?!
@enduml
```

## Diagrs output

**Block 1 · Partial preview** (`sequence` layout)

![Sequence recovery after an invalid command, block 1](invalid-sequence-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `Unrecognized` at `input.puml:28..69`. Unsupported or unrecognized sequence command. Authored command `this is deliberately invalid plantuml !?!`.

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
    "kind": "Unrecognized",
    "command": "this is deliberately invalid plantuml !?!",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

### Surviving participants

```json
{
  "Alice": {
    "name": "Alice"
  }
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/invalid-sequence/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 rejected at oracle line 2. Syntax Error? (Assumed diagram type: sequence)
