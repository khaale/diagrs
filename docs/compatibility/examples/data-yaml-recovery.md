# Malformed YAML followed by a sequence

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The malformed mapping yields a located diagnostic. The following sequence remains inspectable and renders on its own.

## Input

Uses default input permissions (all grants off).

[`recovery.puml`](../../../tests/plantuml-yaml/recovery.puml)

```text
@startyaml
café:
  - valid
 broken: true
@endyaml
@startuml
Alice -> Bob : recovered sibling
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Malformed YAML followed by a sequence, block 1](data-yaml-recovery-block-1-upstream.svg)](data-yaml-recovery-block-1-upstream.svg)

Java reports a rendering diagnostic. Your data does not sound like YAML data.

**diagrs 0.1.0**

No image. Analysis returned no family model.

- `Syntax` at `recovery.puml:29..30`. Invalid YAML: while parsing a block mapping, did not find expected key. Authored command `b`.

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Malformed YAML followed by a sequence, block 2](data-yaml-recovery-block-2-upstream.svg)](data-yaml-recovery-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Malformed YAML followed by a sequence, block 2](data-yaml-recovery-block-2.svg)](data-yaml-recovery-block-2.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structured-data` and 1 diagnostic(s).

- Block 2 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
2
```

### Resource requests

```json
[]
```

### Located YAML syntax error

```json
{
  "family": "diagrs.structured-data",
  "completeness": "Partial",
  "model": null,
  "diagnostics": [
    {
      "kind": "Syntax",
      "command": "b",
      "source_span": {
        "file": "recovery.puml",
        "start_byte": 29,
        "end_byte": 30
      }
    }
  ]
}
```

### Recovered sequence model

```json
{
  "family": "diagrs.sequence",
  "completeness": "Complete",
  "diagnostics": []
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-yaml/recovery.java.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `YAML`.
- Block 2 accepted as `SEQUENCE`.
