# Named subpart with a nested include

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Both renderers select the two network sections in source order. The nested relative include supplies the store used by the selected link.

## Input

Enabled input grants are `local_files`.

[`subpart.puml`](../../../tests/pipeline-consumer/fixtures/include-selection/subpart.puml)

```text
@startuml
!includesub defs/parts.iuml!network
@enduml
```

[`defs/parts.iuml`](../../../tests/pipeline-consumer/fixtures/include-selection/defs/parts.iuml)

```text
' Объявления
!startsub unrelated
component Unrelated
!endsub
!startsub network
component "Клиент" as Client
!include leaf.iuml
!endsub
!startsub network
Client --> Store : чтение
!endsub
```

[`defs/leaf.iuml`](../../../tests/pipeline-consumer/fixtures/include-selection/defs/leaf.iuml)

```text
' База данных
component "Хранилище" as Store
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Named subpart with a nested include, block 1](include-subpart-block-1-upstream-elk.svg)](include-subpart-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Named subpart with a nested include, block 1](include-subpart-block-1.svg)](include-subpart-block-1.svg)

[PNG export](include-subpart-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Named subpart with a nested include, block 1](include-subpart-block-1-upstream.svg)](include-subpart-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Nested resolver addresses

```json
[
  {
    "local_file": "defs/parts.iuml"
  },
  {
    "local_file": "defs/leaf.iuml"
  }
]
```

### Nested declaration and source file

```json
{
  "command": "component \"Хранилище\" as Store",
  "source_span": {
    "file": "defs/leaf.iuml"
  }
}
```

### Selected relation

```json
{
  "label": "чтение"
}
```

</details>
