# Creole image spacing and alignment

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

diagrs reserves vertical padding and places the images at the top, middle and bottom of the same line. Java PlantUML 1.2026.2 displays a decode error for these legacy attributes in standalone Creole.

## Input

Enabled input grants are `local_files`.

[`input.puml`](../../../tests/rich-text/image-attributes.puml)

```text
@startcreole
<size:28>Alignment</size> <img src="chip.gif" valign="top" vspace="2"> <img valign='middle' src = 'chip.gif' vspace='2'> <img src=chip.gif vspace=2 valign=bottom>
Following line
@endcreole
```

Image snapshot [`chip.gif`](../../../tests/rich-text/chip.gif).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole image spacing and alignment, block 1](creole-image-attributes-block-1-upstream.svg)](creole-image-attributes-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Creole image spacing and alignment, block 1](creole-image-attributes-block-1.svg)](creole-image-attributes-block-1.svg)

[PNG export](creole-image-attributes-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": []
}
```

</details>

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
1
```

### Block 1 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.structural",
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
    "image": "chip.gif"
  },
  {
    "image": "chip.gif"
  }
]
```

</details>
