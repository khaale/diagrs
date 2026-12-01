# Local include denied by default

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The same input and side file are available to the consumer. With default permissions, the frontend denies the include before calling the resolver. The resulting component inventory is partial. The authored relation still introduces an implicit BILL, without the procedure-defined display name.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/local-include/input.puml)

```plantuml
@startuml
!include defs.iuml
$endpoint(BILL)
component "Шлюз" as GW
GW --> BILL : запрос
@enduml
```

[`defs.iuml`](../../../tests/plantuml-baseline/cases/local-include/defs.iuml)

```plantuml
!procedure $endpoint($id)
component "Биллинг" as $id
!endprocedure
```

## Diagrs output

**Block 1 · Partial preview** (`elk` layout)

![Local include denied by default, block 1](local-include-denied-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `PolicyDenied` at `input.puml:10..28`. PlantUML input permission denied: local_files. Authored command `!include defs.iuml`.
- `PolicyDenied` at `input.puml:29..44`. PlantUML input permission denied: macros_and_procedures. Authored command `$endpoint(BILL)`.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structural` and 2 diagnostic(s).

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

### Resolver requests

```json
[]
```

### Retained inventory size

```json
2
```

### Retained component

```json
{
  "name": "Шлюз"
}
```

### Block 1 diagnostic locations

```json
[
  {
    "kind": "PolicyDenied",
    "command": "!include defs.iuml",
    "source_span": {
      "file": "input.puml"
    }
  },
  {
    "kind": "PolicyDenied",
    "command": "$endpoint(BILL)",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

### Implicit relationship target

```json
{
  "name": "BILL",
  "implicit": true
}
```

</details>

## Upstream comparison

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/local-include/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
