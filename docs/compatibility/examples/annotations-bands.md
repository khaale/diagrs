# Document bands and family note attachments

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Later directives replace earlier bands, and a top legend sits above the graph. The State, Activity and Timing notes identify a state or transition, the preceding Activity action, and a lifeline at its authored time.

## Input

Uses default input permissions (all grants off).

[`bands.puml`](../../../tests/pipeline-consumer/fixtures/annotations/bands.puml)

```text
@startuml quarry-bands
class Quarry
class Foundry
Quarry --> Foundry : Transfer
left header ReplacedHeader
right header DispatchHeader
title ReplacedTitle
title
**Quarry Dispatch**
Afternoon shift
end title
legend ReplacedLegend
legend top right
**Status key**
end legend
caption ReplacedCaption
caption "Dispatch summary"
left footer ReplacedFooter
center footer DispatchFooter
@enduml

@startuml quarry-state
state Waiting
state Ready
Waiting --> Ready : Loaded
note right of Ready : Batch released
note left on link : Sign-off
caption Release status
@enduml

@startuml quarry-activity
start
:Inspect specimen;
note right : **Check sample**
floating note left
Sample retained
end note
:Log result;
stop
legend right
**Inspections key**
endlegend
@enduml

@startuml quarry-timing
concise "Specimen" as Sample
@0
Sample is Pending
@10
note top of Sample: **Inspect**
@20
Sample is Released
note bottom of Sample
[[https://example.test/lots Lot index]]
end note
title Inspection interval
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Document bands and family note attachments, block 1](annotations-bands-block-1-upstream-elk.svg)](annotations-bands-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Document bands and family note attachments, block 1](annotations-bands-block-1.svg)](annotations-bands-block-1.svg)

[PNG export](annotations-bands-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Document bands and family note attachments, block 1](annotations-bands-block-1-upstream.svg)](annotations-bands-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Document bands and family note attachments, block 2](annotations-bands-block-2-upstream.svg)](annotations-bands-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Document bands and family note attachments, block 2](annotations-bands-block-2.svg)](annotations-bands-block-2.svg)

[PNG export](annotations-bands-block-2.png)

### Block 3

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Document bands and family note attachments, block 3](annotations-bands-block-3-upstream.svg)](annotations-bands-block-3-upstream.svg)

**diagrs 0.1.0**

Preview (`activity` layout)

[![diagrs, Document bands and family note attachments, block 3](annotations-bands-block-3.svg)](annotations-bands-block-3.svg)

[PNG export](annotations-bands-block-3.png)

### Block 4

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Document bands and family note attachments, block 4](annotations-bands-block-4-upstream.svg)](annotations-bands-block-4-upstream.svg)

**diagrs 0.1.0**

Preview (`timing` layout)

[![diagrs, Document bands and family note attachments, block 4](annotations-bands-block-4.svg)](annotations-bands-block-4.svg)

[PNG export](annotations-bands-block-4.png)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.state` and 0 diagnostic(s).

- Block 3 is **Complete** with `diagrs.activity` and 0 diagnostic(s).

- Block 4 is **Complete** with `diagrs.timing` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
4
```

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Block 2 status

```json
{
  "completeness": "Complete"
}
```

### Block 3 status

```json
{
  "completeness": "Complete"
}
```

### Block 4 status

```json
{
  "completeness": "Complete"
}
```

</details>
