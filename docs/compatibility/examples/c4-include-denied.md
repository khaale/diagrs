# C4 include denied by default

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The bundled-library request reaches the policy gate with all grants disabled. The resolver receives no requests. The partial Sequence model keeps the diagnostic and contains no participants or messages.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/c4-container/input.puml)

```text
@startuml
!include <C4/C4_Container>
Person(U, "User")
Container(Api, "API", "Rust")
Rel(U, Api, "calls")
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, C4 include denied by default, block 1](c4-include-denied-block-1-upstream-elk.svg)](c4-include-denied-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Partial preview (`sequence` layout)

[![diagrs, C4 include denied by default, block 1](c4-include-denied-block-1.svg)](c4-include-denied-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `PolicyDenied` at `input.puml:10..36`. PlantUML input permission denied: bundled_libraries. Authored command `!include <C4/C4_Container>`.
- `Unsupported` at `input.puml:37..54`. Unsupported sequence arrow. Authored command `Person(U, "User")`.
- `Unsupported` at `input.puml:55..84`. Unsupported sequence arrow. Authored command `Container(Api, "API", "Rust")`.
- `Unsupported` at `input.puml:85..105`. Unsupported sequence arrow. Authored command `Rel(U, Api, "calls")`.

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, C4 include denied by default, block 1](c4-include-denied-block-1-upstream.svg)](c4-include-denied-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.sequence` and 4 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Resolver requests

```json
[]
```

### Partial block with an empty Sequence model

```json
{
  "completeness": "Partial",
  "model": {
    "participant_count": 0,
    "messages": []
  }
}
```

### Authored include denial

```json
{
  "command": "!include <C4/C4_Container>",
  "kind": "PolicyDenied",
  "message": "PlantUML input permission denied: bundled_libraries",
  "source_span": {
    "file": "input.puml",
    "start_byte": 10,
    "end_byte": 36
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/c4-container/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
