# Nested includes and literal procedure expansion

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The first include resolves another file relative to its own directory. A literal procedure call expands to a component and link with the two include sites and the authored definition.

## Input

Enabled input grants are `local_files`, `macros_and_procedures`.

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m2/expansion.puml)

```text
@startuml
component "Café" as GW
!include defs/outer.iuml
$endpoint(BILL)
@enduml
```

[`defs/outer.iuml`](../../../tests/pipeline-consumer/fixtures/m2/defs/outer.iuml)

```text
!include commands.iuml
```

[`defs/commands.iuml`](../../../tests/pipeline-consumer/fixtures/m2/defs/commands.iuml)

```text
!procedure $endpoint($id)
component "Биллинг" as $id <<catalog.service>>
GW --> $id : запрос
!endprocedure
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Nested includes and literal procedure expansion, block 1](nested-includes-block-1-upstream-elk.svg)](nested-includes-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Nested includes and literal procedure expansion, block 1](nested-includes-block-1.svg)](nested-includes-block-1.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Nested includes and literal procedure expansion, block 1](nested-includes-block-1-upstream.svg)](nested-includes-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Resolver requests in order

```json
[
  {
    "local_file": "defs/outer.iuml"
  },
  {
    "local_file": "defs/commands.iuml"
  }
]
```

### Procedure and include origins

```json
{
  "definition_command": "component \"Биллинг\" as $id <<catalog.service>>",
  "invocation": {
    "file": "input.puml",
    "start_byte": 59,
    "end_byte": 74
  },
  "include_chain": [
    {
      "file": "input.puml"
    },
    {
      "file": "defs/outer.iuml"
    }
  ]
}
```

### Expanded relation

```json
{
  "label": "запрос"
}
```

</details>
