# Creole raster images and compressed sprites

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Scaled JPEG and GIF snapshots appear alongside compact and multiline compressed grayscale sprites in sequence headers, messages and note cells.

## Input

Enabled input grants are `local_files`.

[`input.puml`](../../../tests/rich-text/resources.puml)

```text
@startuml
sprite $badge [8x4/16z] Os1aOcPXPME7KXnGYXDASG4
sprite $grays [8x4/8z] {
Os1aOcPXPME7
KWnGYX5ACG4
}
sprite $shade [8x4/4z] Os1aOcO0OYZ50AKOeHGJ
participant "Publisher <$badge*2>" as A
participant Reader as B
A -> B : JPEG <img:chip.jpg{scale=2}> GIF <img:chip.gif> and <$grays*2>
note over A, B
|= Snapshot |= Evidence |
| <img src="chip.gif"> | [[https://example.test/guide Guide]] |
| <img:chip.jpg> | <#red$shade{scale=2}> |
end note
@enduml
```

Image snapshot [`chip.gif`](../../../tests/rich-text/chip.gif).

Image snapshot [`chip.jpg`](../../../tests/rich-text/chip.jpg).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole raster images and compressed sprites, block 1](creole-resources-block-1-upstream.svg)](creole-resources-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole raster images and compressed sprites, block 1](creole-resources-block-1.svg)](creole-resources-block-1.svg)

[PNG export](creole-resources-block-1.png)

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

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
1
```

### Block 1 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.sequence",
  "diagnostics": []
}
```

### Image resolver trace

```json
[
  {
    "image": "chip.gif"
  },
  {
    "image": "chip.jpg"
  },
  {
    "image": "chip.jpg"
  },
  {
    "image": "chip.gif"
  }
]
```

</details>
