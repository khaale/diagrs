# Creole sprites from local image files

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Sequence messages and notes, structural cards and relation labels reuse bounded color artwork from explicitly granted raster and SVG files.

## Input

Enabled input grants are `local_files`.

[`input.puml`](../../../tests/rich-text/file-sprites.puml)

```text
@startuml
sprite $raster chip.png
sprite $vector chip-vector.svg
participant Client as A
participant Publisher as B
A -> B : **Raster** <$raster*2> **Vector** <$vector*2>
note right of B : <$raster> [[https://example.test/guide Guide]] <$vector>
@enduml

@startuml
sprite $raster chip.jpg
sprite $vector chip-vector.svg
component "**Catalog** <$raster*2>" as Catalog
component "**Delivery** <$vector*2>" as Delivery
Catalog --> Delivery : **Transfer** <$raster>
@enduml
```

Image snapshot [`chip.png`](../../../tests/rich-text/chip.png).

Image snapshot [`chip-vector.svg`](../../../tests/rich-text/chip-vector.svg).

Image snapshot [`chip.jpg`](../../../tests/rich-text/chip.jpg).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole sprites from local image files, block 1](creole-file-sprites-block-1-upstream.svg)](creole-file-sprites-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole sprites from local image files, block 1](creole-file-sprites-block-1.svg)](creole-file-sprites-block-1.svg)

[PNG export](creole-file-sprites-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": [
    "https://example.test/guide"
  ]
}
```

</details>

### Block 2

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Creole sprites from local image files, block 2](creole-file-sprites-block-2-upstream-elk.svg)](creole-file-sprites-block-2-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Creole sprites from local image files, block 2](creole-file-sprites-block-2.svg)](creole-file-sprites-block-2.svg)

[PNG export](creole-file-sprites-block-2.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Creole sprites from local image files, block 2](creole-file-sprites-block-2-upstream.svg)](creole-file-sprites-block-2-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
2
```

### Sequence analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.sequence",
  "diagnostics": []
}
```

### Structural analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.structural",
  "diagnostics": []
}
```

### One image read per declaration

```json
[
  {
    "image": "chip.png"
  },
  {
    "image": "chip-vector.svg"
  },
  {
    "image": "chip.jpg"
  },
  {
    "image": "chip-vector.svg"
  }
]
```

</details>
