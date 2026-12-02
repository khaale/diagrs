# Commands split by PlantUML comments

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Special inline comments splice a component keyword and a relation arrow. A separate malformed command retains a UTF-8 diagnostic range, and the final diagram renders independently.

## Input

Uses default input permissions (all grants off).

[`split.puml`](../../../tests/pipeline-consumer/fixtures/comments/split.puml)

```text
@startuml
com/'''keyword'''/ponent "Café" as A
component B
A -/'''arrow-2'''/-> B : livré
@enduml
@startuml
component "Échec" /'''gap'''/ as C ???
component Recovery
@enduml
@startuml
component Sibling
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Commands split by PlantUML comments, block 1](comments-split-block-1-upstream-elk.svg)](comments-split-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Commands split by PlantUML comments, block 1](comments-split-block-1.svg)](comments-split-block-1.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Commands split by PlantUML comments, block 1](comments-split-block-1-upstream.svg)](comments-split-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

No image. Java PlantUML rejected the input at oracle line 1. Syntax Error? (Assumed diagram type: sequence)

**diagrs 0.1.0**

Partial preview (`elk` layout)

[![diagrs, Commands split by PlantUML comments, block 2](comments-split-block-2.svg)](comments-split-block-2.svg)

The SVG shows the surviving model. See diagnostics below.

- `Unsupported` at `split.puml:110..149`. Unsupported declaration suffix. Authored command `component "Échec" /'''gap'''/ as C ???`.

### Block 3

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Commands split by PlantUML comments, block 3](comments-split-block-3-upstream-elk.svg)](comments-split-block-3-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Commands split by PlantUML comments, block 3](comments-split-block-3.svg)](comments-split-block-3.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Commands split by PlantUML comments, block 3](comments-split-block-3-upstream.svg)](comments-split-block-3-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

- Block 2 is **Partial** with `diagrs.structural` and 1 diagnostic(s).

- Block 3 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Independent frames

```json
3
```

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Non-ASCII component name

```json
"Café"
```

### Authored split keyword comment

```json
"/'''keyword'''/"
```

### Authored split arrow comment

```json
"/'''arrow-2'''/"
```

### Block 2 status

```json
{
  "completeness": "Partial"
}
```

### Diagnostic includes the original bytes after the gap

```json
[
  {
    "source_span": {
      "file": "split.puml",
      "start_byte": 110,
      "end_byte": 149
    }
  }
]
```

### Block 3 status

```json
{
  "completeness": "Complete"
}
```

</details>
