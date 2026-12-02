# Sequence and structural annotation placement

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Across notes span three lifelines, bare side notes identify Quarry, and colored callouts follow their branch messages. Simple and qualified classifier targets remain distinct. The Class and Object legends align to the right.

## Input

Uses default input permissions (all grants off).

[`placement.puml`](../../../tests/pipeline-consumer/fixtures/annotations/placement.puml)

```text
@startuml quarry-sequence
participant Surveyor
participant Quarry
participant Foundry
Surveyor -> Quarry : Request
alt Stock available
note across: **Stock report**
note across
|= Material |= Lot |
| Basalt | 17 |
end note
note right Quarry: **Ready for inspection**
note right Quarry
[[https://example.test/lots Lot index]]
end note
Quarry -> Foundry : Dispatch
note left #tomato: Dispatch receipt
else Stock missing
Quarry -> Surveyor : Delay
note right #cyan
Delay receipt
end note
end
@enduml

@startuml quarry-class
class Basalt
package Quarry {
  class Basalt {
    int grade
  }
  note left of Basalt : **Local material**
}
class Foundry
note bottom: Last classifier
Quarry.Basalt --> Foundry : Supplied to
note right of Quarry.Basalt
|= Grade |= Batch |
| A | 17 |
end note
note right of Basalt : **Catalog material**
note on link : Delivery record
note left of Quarry.Basalt::grade
Grade field
end note
legend right
**Materials key**
[[https://example.test/lots Lot index]]
endlegend
@enduml

@startuml quarry-object
object "Specimen A" as Sample
object Ledger
Sample --> Ledger : Logged in
legend right
**Ledger key**
|= Code |= Lot |
| QT | 17 |
end legend
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Sequence and structural annotation placement, block 1](annotations-placement-block-1-upstream.svg)](annotations-placement-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Sequence and structural annotation placement, block 1](annotations-placement-block-1.svg)](annotations-placement-block-1.svg)

[PNG export](annotations-placement-block-1.png)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Sequence and structural annotation placement, block 2](annotations-placement-block-2-upstream-elk.svg)](annotations-placement-block-2-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Sequence and structural annotation placement, block 2](annotations-placement-block-2.svg)](annotations-placement-block-2.svg)

[PNG export](annotations-placement-block-2.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Sequence and structural annotation placement, block 2](annotations-placement-block-2-upstream.svg)](annotations-placement-block-2-upstream.svg)

### Block 3

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Sequence and structural annotation placement, block 3](annotations-placement-block-3-upstream-elk.svg)](annotations-placement-block-3-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Sequence and structural annotation placement, block 3](annotations-placement-block-3.svg)](annotations-placement-block-3.svg)

[PNG export](annotations-placement-block-3.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Sequence and structural annotation placement, block 3](annotations-placement-block-3-upstream.svg)](annotations-placement-block-3-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

- Block 3 is **Complete** with `diagrs.structural.object` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
3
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

</details>
