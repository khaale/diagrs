# Creole lists, rules and guards in Activity

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Multiline actions preserve the guide’s nested lists and titled rule, inline image, and link. Decision and branch labels use the same rich-text measurement.

## Input

Enabled input grants are `local_files`.

[`input.puml`](../../../tests/rich-text/activity.puml)

```text
@startuml
start
:**Intake**
* Marker One
** Marker Inner
*** Marker Third Level
# Marker Two
## Marker Ordered Child;
if (**Ready?**) then (//yes//)
:**Review**
..Rule Title..
[[https://example.test/guide Guide]] <img:chip.png{scale=2}>;
else (//no//)
:Wait;
endif
stop
@enduml
```

Image snapshot [`chip.png`](../../../tests/rich-text/chip.png).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole lists, rules and guards in Activity, block 1](creole-activity-block-1-upstream.svg)](creole-activity-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`activity` layout)

[![diagrs, Creole lists, rules and guards in Activity, block 1](creole-activity-block-1.svg)](creole-activity-block-1.svg)

[PNG export](creole-activity-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": [
    "https://example.test/guide"
  ]
}
```

</details>

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.activity` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
1
```

### Block 1 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.activity",
  "diagnostics": []
}
```

### Image resolver trace

```json
[
  {
    "image": "chip.png"
  }
]
```

</details>
