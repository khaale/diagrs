# Malformed JSON followed by Files

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A trailing comma produces a located JSON diagnostic. The following Files block retains its own model and image. Java reports OTHER (Json) in syntax mode and renders its error card.

## Input

Uses default input permissions (all grants off).

[`recovery.puml`](../../../tests/plantuml-files-json/recovery.puml)

```text
@startjson
{"clé": [true, ]}
@endjson
@startfiles
/recovered/next.txt
@endfiles
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Malformed JSON followed by Files, block 1](data-recovery-block-1-upstream.svg)](data-recovery-block-1-upstream.svg)

Java reports a rendering diagnostic. Your data does not sound like JSON data.

**diagrs 0.1.0**

No image. Analysis returned no family model.

- `Syntax` at `recovery.puml:27..28`. Expected a JSON value. Authored command `]`.

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Malformed JSON followed by Files, block 2](data-recovery-block-2-upstream.svg)](data-recovery-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`outline` layout)

[![diagrs, Malformed JSON followed by Files, block 2](data-recovery-block-2.svg)](data-recovery-block-2.svg)

[PNG export](data-recovery-block-2.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "recovered",
      "fill": "#223141"
    },
    {
      "text": "next.txt",
      "fill": "#223141"
    }
  ]
}
```

</details>

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structured-data` and 1 diagnostic(s).

- Block 2 is **Complete** with `diagrs.files` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
2
```

### Resource requests

```json
[]
```

### Malformed JSON diagnosis

```json
{
  "family": "diagrs.structured-data",
  "completeness": "Partial",
  "model": null,
  "projection": {
    "status": "missing_model"
  },
  "diagnostics": [
    {
      "kind": "Syntax",
      "command": "]",
      "source_span": {
        "file": "recovery.puml",
        "start_byte": 27,
        "end_byte": 28
      }
    }
  ]
}
```

### Block 2 analysis

```json
{
  "family": "diagrs.files",
  "completeness": "Complete",
  "diagnostics": [],
  "projection": {
    "status": "available",
    "schema_id": "urn:diagrs:files:1"
  },
  "model": {
    "kind": "files"
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-files-json/recovery.java.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `JSON`.
- Block 2 accepted as `FILES`.
