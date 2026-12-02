# Typed nested YAML

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A UTF-8 mapping contains decoded quoted text, ordered arrays, nested tables and exact large numbers.

## Input

Uses default input permissions (all grants off).

[`nested.puml`](../../../tests/plantuml-yaml/nested.puml)

```text
@startyaml
# Comment before the first key
café:
  clé: 'été "quoted" # data'
items:
  - true
  - false
  - null
  - -1.2300e+42
  - "null"
  - nested: value
  - []
empty: {}
count: 9007199254740993123456789
@endyaml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Typed nested YAML, block 1](data-yaml-nested-block-1-upstream.svg)](data-yaml-nested-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`outline` layout)

[![diagrs, Typed nested YAML, block 1](data-yaml-nested-block-1.svg)](data-yaml-nested-block-1.svg)

[PNG export](data-yaml-nested-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "café",
      "fill": "#000000"
    },
    {
      "text": "items",
      "fill": "#000000"
    },
    {
      "text": "empty",
      "fill": "#000000"
    },
    {
      "text": "count",
      "fill": "#000000"
    },
    {
      "text": "9007199254740993123456789",
      "fill": "#000000"
    },
    {
      "text": "clé",
      "fill": "#000000"
    },
    {
      "text": "été \"quoted\" # data",
      "fill": "#000000"
    },
    {
      "text": "true",
      "fill": "#000000"
    },
    {
      "text": "false",
      "fill": "#000000"
    },
    {
      "text": "null",
      "fill": "#000000"
    },
    {
      "text": "-1.2300e+42",
      "fill": "#000000"
    },
    {
      "text": "null",
      "fill": "#000000"
    },
    {
      "text": "nested",
      "fill": "#000000"
    },
    {
      "text": "value",
      "fill": "#000000"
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

### Portable projection

```json
{
  "status": "available",
  "schema_id": "urn:diagrs:structured-data:1"
}
```

### Authored order, scalar types and mapping key byte ranges

```json
[
  {
    "id": 0,
    "kind": "string",
    "value": "été \"quoted\" # data"
  },
  {
    "id": 1,
    "kind": "object",
    "value": [
      {
        "key": "clé",
        "key_origin": {
          "authored": {
            "end": 55,
            "source_id": "nested.puml",
            "start": 51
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
    "value": "-1.2300e+42"
  },
  {
    "id": 6,
    "kind": "string",
    "value": "null"
  },
  {
    "id": 7,
    "kind": "string",
    "value": "value"
  },
  {
    "id": 8,
    "kind": "object",
    "value": [
      {
        "key": "nested",
        "key_origin": {
          "authored": {
            "end": 153,
            "source_id": "nested.puml",
            "start": 147
          }
        },
        "value": 7
      }
    ]
  },
  {
    "id": 9,
    "kind": "array",
    "value": []
  },
  {
    "id": 10,
    "kind": "array",
    "value": [
      2,
      3,
      4,
      5,
      6,
      8,
      9
    ]
  },
  {
    "id": 11,
    "kind": "object",
    "value": []
  },
  {
    "id": 12,
    "kind": "number",
    "value": "9007199254740993123456789"
  },
  {
    "id": 13,
    "kind": "object",
    "value": [
      {
        "key": "café",
        "key_origin": {
          "authored": {
            "end": 47,
            "source_id": "nested.puml",
            "start": 42
          }
        },
        "value": 1
      },
      {
        "key": "items",
        "key_origin": {
          "authored": {
            "end": 86,
            "source_id": "nested.puml",
            "start": 81
          }
        },
        "value": 10
      },
      {
        "key": "empty",
        "key_origin": {
          "authored": {
            "end": 173,
            "source_id": "nested.puml",
            "start": 168
          }
        },
        "value": 11
      },
      {
        "key": "count",
        "key_origin": {
          "authored": {
            "end": 183,
            "source_id": "nested.puml",
            "start": 178
          }
        },
        "value": 12
      }
    ]
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-yaml/nested.java.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `YAML`.
