# Authored component layout pragma

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The component block retains the authored ELK request with its source location. The public rendering pipeline resolves the request and exports the analysis block. Catalog is an explicit component, and the undeclared Search endpoint is an implicit interface with a separate label.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/compatibility/component-layout.puml)

```text
@startuml
!pragma layout ELK
component Catalog
Catalog --> Search : indexes
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Authored component layout pragma, block 1](component-layout-block-1-upstream.svg)](component-layout-block-1-upstream.svg)

Identical to the authored reference.

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Authored component layout pragma, block 1](component-layout-block-1.svg)](component-layout-block-1.svg)

[PNG export](component-layout-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "Catalog",
      "fill": "#1e2a39"
    },
    {
      "text": "Search",
      "fill": "#1e2a39"
    },
    {
      "text": "indexes",
      "fill": "#1e2a39"
    }
  ],
  "path_fills": [
    "#f7fafc"
  ]
}
```

</details>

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

### Layout request

```json
{
  "name": "ELK",
  "source_span": {
    "file": "input.puml",
    "start_byte": 10,
    "end_byte": 28
  }
}
```

### Search endpoint kind

```json
{
  "kind": "Interface",
  "implicit": true
}
```

</details>
