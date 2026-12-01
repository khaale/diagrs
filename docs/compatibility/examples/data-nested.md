# Typed nested JSON

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The diagram shows Unicode keys, an escaped string, ordered mixed array values and empty collections. Inspection keeps the exact number tokens.

## Input

Uses default input permissions (all grants off).

[`nested.puml`](../../../tests/plantuml-files-json/nested.puml)

```text
@startjson
{
  "café": {"clé": "ligne\n\"été\""},
  "items": [true, false, null, -1.2300e+42, "null", {}, []],
  "count": 9007199254740993
}
@endjson
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Typed nested JSON, block 1](data-nested-block-1-upstream.svg)](data-nested-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`outline` layout)

[![diagrs, Typed nested JSON, block 1](data-nested-block-1.svg)](data-nested-block-1.svg)

[PNG export](data-nested-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "object",
      "fill": "#223141"
    },
    {
      "text": "café",
      "fill": "#223141"
    },
    {
      "text": "object",
      "fill": "#223141"
    },
    {
      "text": "clé",
      "fill": "#223141"
    },
    {
      "text": "\"ligne\\n\\\"été\\\"\"",
      "fill": "#1a644f"
    },
    {
      "text": "items",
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
      "text": "true",
      "fill": "#6e3f87"
    },
    {
      "text": "[1]",
      "fill": "#223141"
    },
    {
      "text": "false",
      "fill": "#6e3f87"
    },
    {
      "text": "[2]",
      "fill": "#223141"
    },
    {
      "text": "null",
      "fill": "#6e3f87"
    },
    {
      "text": "[3]",
      "fill": "#223141"
    },
    {
      "text": "-1.2300e+42",
      "fill": "#2353a3"
    },
    {
      "text": "[4]",
      "fill": "#223141"
    },
    {
      "text": "\"null\"",
      "fill": "#1a644f"
    },
    {
      "text": "[5]",
      "fill": "#223141"
    },
    {
      "text": "{}",
      "fill": "#223141"
    },
    {
      "text": "[6]",
      "fill": "#223141"
    },
    {
      "text": "[]",
      "fill": "#223141"
    },
    {
      "text": "count",
      "fill": "#223141"
    },
    {
      "text": "9007199254740993",
      "fill": "#2353a3"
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
11
```

### Typed values and separate key and value byte ranges

```json
[
  {
    "id": 0,
    "kind": "string",
    "value": "ligne\n\"été\"",
    "origin": {
      "authored": {
        "source_id": "nested.puml",
        "start": 33,
        "end": 51
      }
    }
  },
  {
    "id": 1,
    "kind": "object",
    "value": [
      {
        "key": "clé",
        "key_origin": {
          "authored": {
            "source_id": "nested.puml",
            "start": 25,
            "end": 31
          }
        },
        "value": 0
      }
    ]
  },
  {
    "id": 2,
    "kind": "boolean",
    "value": true
  },
  {
    "id": 3,
    "kind": "boolean",
    "value": false
  },
  {
    "id": 4,
    "kind": "null",
    "value": null
  },
  {
    "id": 5,
    "kind": "number",
    "value": "-1.2300e+42",
    "origin": {
      "authored": {
        "source_id": "nested.puml",
        "start": 85,
        "end": 96
      }
    }
  },
  {
    "id": 6,
    "kind": "string",
    "value": "null"
  },
  {
    "id": 7,
    "kind": "object",
    "value": []
  },
  {
    "id": 8,
    "kind": "array",
    "value": []
  },
  {
    "id": 9,
    "kind": "array",
    "value": [
      2,
      3,
      4,
      5,
      6,
      7,
      8
    ]
  },
  {
    "id": 10,
    "kind": "number",
    "value": "9007199254740993"
  },
  {
    "id": 11,
    "kind": "object",
    "value": [
      {
        "key": "café",
        "key_origin": {
          "authored": {
            "source_id": "nested.puml",
            "start": 15,
            "end": 22
          }
        },
        "value": 1
      },
      {
        "key": "items",
        "key_origin": {
          "authored": {
            "source_id": "nested.puml",
            "start": 56,
            "end": 63
          }
        },
        "value": 9
      },
      {
        "key": "count",
        "key_origin": {
          "authored": {
            "source_id": "nested.puml",
            "start": 117,
            "end": 124
          }
        },
        "value": 10
      }
    ]
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-files-json/nested.java.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `JSON`.
