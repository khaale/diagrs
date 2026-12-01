# Components around block comments

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Three component commands survive inline and multiline block comments. Their locations point to the authored commands.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m2/comments.puml)

```text
@startuml
component A
/' comment '/ component B
/' comment on
   two lines '/
component C /' trailing '/
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Components around block comments, block 1](block-comments-block-1-upstream-elk.svg)](block-comments-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Components around block comments, block 1](block-comments-block-1.svg)](block-comments-block-1.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Components around block comments, block 1](block-comments-block-1-upstream.svg)](block-comments-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Parsed commands with authored byte ranges

```json
[
  {
    "text": "component A",
    "source_span": {
      "file": "input.puml",
      "start_byte": 10,
      "end_byte": 21
    }
  },
  {
    "text": "component B",
    "source_span": {
      "file": "input.puml",
      "start_byte": 36,
      "end_byte": 47
    }
  },
  {
    "text": "component C",
    "source_span": {
      "file": "input.puml",
      "start_byte": 78,
      "end_byte": 89
    }
  }
]
```

### Surviving components

```json
3
```

</details>
