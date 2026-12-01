# Named and indexed local include blocks

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Both selectors pick the second body in diagrs. Pinned Java 1.2026.2 accepts both commands and displays the first body in each block.

## Input

Enabled input grants are `local_files`.

[`selectors.puml`](../../../tests/pipeline-consumer/fixtures/include-selection/selectors.puml)

```text
@startuml
!include blocks.puml!detail
@enduml

@startuml
!include blocks.puml!1
@enduml
```

[`blocks.puml`](../../../tests/pipeline-consumer/fixtures/include-selection/blocks.puml)

```text
' 入口 — include library
@startuml(id=first)
component "Не выбран" as Other
@enduml
/' @startuml(id=detail) '/
@startuml(id=detail)
component "Сервис" as Service
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Named and indexed local include blocks, block 1](include-block-selectors-block-1-upstream-elk.svg)](include-block-selectors-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Named and indexed local include blocks, block 1](include-block-selectors-block-1.svg)](include-block-selectors-block-1.svg)

[PNG export](include-block-selectors-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Named and indexed local include blocks, block 1](include-block-selectors-block-1-upstream.svg)](include-block-selectors-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Named and indexed local include blocks, block 2](include-block-selectors-block-2-upstream-elk.svg)](include-block-selectors-block-2-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Named and indexed local include blocks, block 2](include-block-selectors-block-2.svg)](include-block-selectors-block-2.svg)

[PNG export](include-block-selectors-block-2.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Named and indexed local include blocks, block 2](include-block-selectors-block-2-upstream.svg)](include-block-selectors-block-2-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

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

### Resolver addresses omit selectors

```json
[
  {
    "local_file": "blocks.puml"
  },
  {
    "local_file": "blocks.puml"
  }
]
```

### Selected declaration with UTF-8 bytes

```json
{
  "command": "component \"Сервис\" as Service",
  "source_span": {
    "file": "blocks.puml",
    "start_byte": 144
  }
}
```

### Selected declaration with UTF-8 bytes

```json
{
  "command": "component \"Сервис\" as Service",
  "source_span": {
    "file": "blocks.puml",
    "start_byte": 144
  }
}
```

</details>
