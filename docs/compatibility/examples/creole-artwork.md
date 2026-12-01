# Creole vector snapshots and sprite encodings

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A bounded local SVG and three sprite encodings show intrinsic artwork, packed grayscale, palette color, and inline shapes alongside a passive link.

## Input

Enabled input grants are `local_files`.

[`input.puml`](../../../tests/rich-text/artwork.puml)

```text
@startuml
sprite $packed4 [4x5/4] {
6Rin
m4Oi
}
sprite $packed8 [4x3/8] {
1AJS
GOWe
}
sprite $palette [3x2/color] {
w.%k.^
$G!#zz
}
sprite orbit <svg viewBox="0 0 12 10">
<ellipse cx="6" cy="5" rx="4" ry="2" fill="#1390a0" transform="rotate(30 6 5)"/>
<circle cx="6" cy="5" r="1" fill="#ffb000"/>
</svg>
participant "Publisher <$packed4*3>" as A
participant Reader as B
A -> B : Snapshot <img:chip-vector.svg{scale=2}> Palette <$palette*6>
note over A, B
|= Packed grayscale |= Inline shapes |
| <$packed8{scale=3}> | <$orbit*2> [[https://example.test/guide Guide]] |
end note
@enduml
```

Image snapshot [`chip-vector.svg`](../../../tests/rich-text/chip-vector.svg).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole vector snapshots and sprite encodings, block 1](creole-artwork-block-1-upstream.svg)](creole-artwork-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole vector snapshots and sprite encodings, block 1](creole-artwork-block-1.svg)](creole-artwork-block-1.svg)

[PNG export](creole-artwork-block-1.png)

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
    "image": "chip-vector.svg"
  }
]
```

</details>
