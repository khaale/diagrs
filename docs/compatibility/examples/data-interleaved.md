# Interleaved Files paths

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The renderer groups authored paths by directory in first appearance order. The two same.txt leaves remain distinct.

## Input

Uses default input permissions (all grants off).

[`interleaved.puml`](../../../tests/plantuml-files-json/interleaved.puml)

```text
@startfiles
/A/same.txt
/B/same.txt
/A/readme.md
/A/nested/code.rs
/overview.txt
@endfiles
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Interleaved Files paths, block 1](data-interleaved-block-1-upstream.svg)](data-interleaved-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`outline` layout)

[![diagrs, Interleaved Files paths, block 1](data-interleaved-block-1.svg)](data-interleaved-block-1.svg)

[PNG export](data-interleaved-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "A",
      "fill": "#223141"
    },
    {
      "text": "same.txt",
      "fill": "#223141"
    },
    {
      "text": "readme.md",
      "fill": "#223141"
    },
    {
      "text": "nested",
      "fill": "#223141"
    },
    {
      "text": "code.rs",
      "fill": "#223141"
    },
    {
      "text": "B",
      "fill": "#223141"
    },
    {
      "text": "same.txt",
      "fill": "#223141"
    },
    {
      "text": "overview.txt",
      "fill": "#223141"
    }
  ]
}
```

</details>

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.files` and 0 diagnostic(s).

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

### Path entries, parents and first segment locations

```json
[
  {
    "id": 0,
    "name": "A",
    "parent": null,
    "kind": "directory",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 13,
        "end": 14
      }
    }
  },
  {
    "id": 1,
    "name": "same.txt",
    "parent": 0,
    "kind": "file",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 15,
        "end": 23
      }
    }
  },
  {
    "id": 2,
    "name": "B",
    "parent": null,
    "kind": "directory",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 25,
        "end": 26
      }
    }
  },
  {
    "id": 3,
    "name": "same.txt",
    "parent": 2,
    "kind": "file",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 27,
        "end": 35
      }
    }
  },
  {
    "id": 4,
    "name": "readme.md",
    "parent": 0,
    "kind": "file",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 39,
        "end": 48
      }
    }
  },
  {
    "id": 5,
    "name": "nested",
    "parent": 0,
    "kind": "directory",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 52,
        "end": 58
      }
    }
  },
  {
    "id": 6,
    "name": "code.rs",
    "parent": 5,
    "kind": "file",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 59,
        "end": 66
      }
    }
  },
  {
    "id": 7,
    "name": "overview.txt",
    "parent": null,
    "kind": "file",
    "origin": {
      "authored": {
        "source_id": "interleaved.puml",
        "start": 68,
        "end": 80
      }
    }
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-files-json/interleaved.java.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `FILES`.
