# Creole WebP snapshots and file sprites

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A static VP8 file supplies an inline image and a reusable sprite. Both are measured at intrinsic and triple scale, beside a passive hyperlink.

## Input

Enabled input grants are `local_files`.

[`input.puml`](../../../tests/rich-text/webp.puml)

```text
@startuml
sprite $badge chip.webp
participant Caller as A
participant Receiver as B
A -> B : **Badge** <$badge*3> / **Image** <img:chip.webp{scale=3}>
note right of B : <$badge> [[https://example.test/guide Guide]] <img:chip.webp>
@enduml
```

Image snapshot [`chip.webp`](../../../tests/rich-text/chip.webp).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole WebP snapshots and file sprites, block 1](creole-webp-block-1-upstream.svg)](creole-webp-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole WebP snapshots and file sprites, block 1](creole-webp-block-1.svg)](creole-webp-block-1.svg)

[PNG export](creole-webp-block-1.png)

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
    "image": "chip.webp"
  },
  {
    "image": "chip.webp"
  },
  {
    "image": "chip.webp"
  }
]
```

</details>
