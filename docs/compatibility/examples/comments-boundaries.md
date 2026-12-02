# PlantUML comment boundaries and quoted text

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Ordinary comment delimiters inside a quoted label survive. Special inline comments splice quoted text, comment lines in a continuation disappear, and the sequence sibling keeps its apostrophe.

## Input

Uses default input permissions (all grants off).

[`boundaries.puml`](../../../tests/pipeline-consumer/fixtures/comments/boundaries.puml)

```text
@startuml
' a line comment containing @enduml
/' opening
component Ghost
nested /' opener does not start a new level
'/
/' leading '/ component "Café /' raw '/" as A
component "Thé/'''tag'''/ chaud" as B /' trailing '/
/' both '/ component Hidden /' boundaries '/
compo\
' skipped continuation line
/' skipped continuation block
discard this
'/
nent C
A --> B
B --> C
@enduml
@startuml
participant Client
Client -> Service : après ' encore
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, PlantUML comment boundaries and quoted text, block 1](comments-boundaries-block-1-upstream-elk.svg)](comments-boundaries-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, PlantUML comment boundaries and quoted text, block 1](comments-boundaries-block-1.svg)](comments-boundaries-block-1.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, PlantUML comment boundaries and quoted text, block 1](comments-boundaries-block-1-upstream.svg)](comments-boundaries-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, PlantUML comment boundaries and quoted text, block 2](comments-boundaries-block-2-upstream.svg)](comments-boundaries-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, PlantUML comment boundaries and quoted text, block 2](comments-boundaries-block-2.svg)](comments-boundaries-block-2.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Independent frames

```json
2
```

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Quoted ordinary delimiters

```json
"Café /' raw '/"
```

### Quoted special splice

```json
"Thé chaud"
```

### Component count excludes hidden commands

```json
3
```

### Block 2 status

```json
{
  "completeness": "Complete"
}
```

</details>
