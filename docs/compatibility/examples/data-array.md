# JSON root array

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Array items retain their positions. Both authored occurrences of the duplicate object key remain visible.

## Input

Uses default input permissions (all grants off).

[`array.puml`](../../../tests/plantuml-files-json/array.puml)

```text
@startjson
[null, {"same": 1, "same": 2}, ["first", "second"]]
@endjson
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, JSON root array, block 1](data-array-block-1-upstream.svg)](data-array-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`outline` layout)

[![diagrs, JSON root array, block 1](data-array-block-1.svg)](data-array-block-1.svg)

[PNG export](data-array-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "array",
      "fill": "#223141"
    },
    {
      "text": "[0]",
      "fill": "#223141"
    },
    {
      "text": "null",
      "fill": "#6e3f87"
    },
    {
      "text": "[1]",
      "fill": "#223141"
    },
    {
      "text": "object",
      "fill": "#223141"
    },
    {
      "text": "same",
      "fill": "#223141"
    },
    {
      "text": "1",
      "fill": "#2353a3"
    },
    {
      "text": "same",
      "fill": "#223141"
    },
    {
      "text": "2",
      "fill": "#2353a3"
    },
    {
      "text": "[2]",
      "fill": "#223141"
    },
    {
      "text": "array",
      "fill": "#223141"
    },
    {
      "text": "[0]",
      "fill": "#223141"
    },
    {
      "text": "\"first\"",
      "fill": "#1a644f"
    },
    {
      "text": "[1]",
      "fill": "#223141"
    },
    {
      "text": "\"second\"",
      "fill": "#1a644f"
    }
  ]
}
```

</details>

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structured-data` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Resource requests

```json
[]
```

### Block 1 analysis

```json
{
  "family": "diagrs.structured-data",
  "completeness": "Complete",
  "diagnostics": [],
  "projection": {
    "status": "available",
    "schema_id": "urn:diagrs:structured-data:1"
  },
  "model": {
    "kind": "structured_data"
  }
}
```

### Root identity

```json
7
```

### Array order and repeated keys

```json
[
  {
    "id": 0,
    "kind": "null",
    "value": null
  },
  {
    "id": 1,
    "kind": "number",
    "value": "1"
  },
  {
    "id": 2,
    "kind": "number",
    "value": "2"
  },
  {
    "id": 3,
    "kind": "object",
    "value": [
      {
        "key": "same",
        "value": 1
      },
      {
        "key": "same",
        "value": 2
      }
    ]
  },
  {
    "id": 4,
    "kind": "string",
    "value": "first"
  },
  {
    "id": 5,
    "kind": "string",
    "value": "second"
  },
  {
    "id": 6,
    "kind": "array",
    "value": [
      4,
      5
    ]
  },
  {
    "id": 7,
    "kind": "array",
    "value": [
      0,
      3,
      6
    ]
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-files-json/array.java.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `JSON`.
