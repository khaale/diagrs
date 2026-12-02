# Class members, composition and ER cardinality

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Nested member types, colored spots, whole-part relationships and Information Engineering connectors. Independent Sequence blocks exercise both quoted and bare entity participants.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/class-er/input.puml)

```text
@startuml
class "Transit Crate" as Crate <<(Q,#58BFA2) dispatch>>
class Token {
  +identifiers : UUID[]
  -Map<String, List<UUID[]>> lookup
  #merge(values : Map<String, List<UUID[]>>, UUID[] fallback) : Set<UUID[]>
  ~ List<String> list()
  {static} + limit : int
  {abstract} + refresh()
}
class Bundle
Crate "1" *-- "0..*" Token : holds
Token "many" --* "1" Bundle : contains
@enduml
@startuml
entity "Sampling Run" as Run {
  *code : uuid <<PK>>
  --
  started : timestamp
  *size : decimal(10,2)
}
entity "Measured Point" as Pt {
  *run_code : uuid <<FK>>
  status
}
entity Archive
Run ||--o{ Pt : collects
Pt }|..o| Run : retries
Run |o--|| Archive
Pt }o--|{ Archive
Run }--{ Pt
@enduml
@startuml
entity "Meter Head" as MH
participant Store
MH ->o Store : send sample
@enduml
@startuml
entity "Pulse" as P
entity Receiver
P -> Receiver : send pulse
@enduml
@startuml
entity "Sample Lot" as Lot
entity "Sample Plate" as Plate
Lot||..o{Plate : plates
@enduml
@startuml
Spindle "one" --* "1" Reel : stores
Reel o-- Spool : groups
@enduml
@startuml
class Queue
class Bin
Queue "1" <-- "*" Bin : dispatch
Bin -- "Production Bin"
class "Production Bin"
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class members, composition and ER cardinality, block 1](class-er-block-1-upstream-elk.svg)](class-er-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Class members, composition and ER cardinality, block 1](class-er-block-1.svg)](class-er-block-1.svg)

[PNG export](class-er-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class members, composition and ER cardinality, block 1](class-er-block-1-upstream.svg)](class-er-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class members, composition and ER cardinality, block 2](class-er-block-2-upstream-elk.svg)](class-er-block-2-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Class members, composition and ER cardinality, block 2](class-er-block-2.svg)](class-er-block-2.svg)

[PNG export](class-er-block-2.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class members, composition and ER cardinality, block 2](class-er-block-2-upstream.svg)](class-er-block-2-upstream.svg)

### Block 3

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Class members, composition and ER cardinality, block 3](class-er-block-3-upstream.svg)](class-er-block-3-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Class members, composition and ER cardinality, block 3](class-er-block-3.svg)](class-er-block-3.svg)

### Block 4

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Class members, composition and ER cardinality, block 4](class-er-block-4-upstream.svg)](class-er-block-4-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Class members, composition and ER cardinality, block 4](class-er-block-4.svg)](class-er-block-4.svg)

### Block 5

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class members, composition and ER cardinality, block 5](class-er-block-5-upstream-elk.svg)](class-er-block-5-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Class members, composition and ER cardinality, block 5](class-er-block-5.svg)](class-er-block-5.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class members, composition and ER cardinality, block 5](class-er-block-5-upstream.svg)](class-er-block-5-upstream.svg)

### Block 6

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class members, composition and ER cardinality, block 6](class-er-block-6-upstream-elk.svg)](class-er-block-6-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Class members, composition and ER cardinality, block 6](class-er-block-6.svg)](class-er-block-6.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class members, composition and ER cardinality, block 6](class-er-block-6-upstream.svg)](class-er-block-6-upstream.svg)

### Block 7

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class members, composition and ER cardinality, block 7](class-er-block-7-upstream-elk.svg)](class-er-block-7-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Class members, composition and ER cardinality, block 7](class-er-block-7.svg)](class-er-block-7.svg)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class members, composition and ER cardinality, block 7](class-er-block-7-upstream.svg)](class-er-block-7-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

- Block 3 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

- Block 4 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

- Block 5 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

- Block 6 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

- Block 7 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Spot letter, color and stereotype role

```json
{
  "spot": {
    "letter": "Q",
    "color": [
      88,
      191,
      162
    ]
  },
  "stereotypes": [
    "dispatch"
  ]
}
```

### Nested types and ordered parameters

```json
{
  "name": "merge",
  "type_name": "Set<UUID[]>",
  "parameters": [
    {
      "name": "values",
      "type_name": "Map<String, List<UUID[]>>"
    },
    {
      "name": "fallback",
      "type_name": "UUID[]"
    }
  ]
}
```

### Right-hand diamond keeps each endpoint label

```json
{
  "kind": "composition",
  "from": 2,
  "to": 1,
  "from_end": {
    "multiplicity": "1"
  },
  "to_end": {
    "multiplicity": "many"
  }
}
```

### Required field with an authored role

```json
{
  "name": "code",
  "type_name": "uuid",
  "required": true,
  "stereotypes": [
    "PK"
  ]
}
```

### Exactly one to zero or many

```json
{
  "kind": "entity_relationship",
  "from": 0,
  "to": 1,
  "from_end": {
    "cardinality": "exactly_one"
  },
  "to_end": {
    "cardinality": "zero_or_many"
  }
}
```

### Explicit participant keeps the Sequence family

```json
"diagrs.sequence"
```

### Two bodyless entities with a message also stay Sequence

```json
"diagrs.sequence"
```

### A bodyless crow’s-foot diagram resolves as Class

```json
"diagrs.structural.class"
```

### A relation-only input creates the whole and part

```json
{
  "kind": "composition",
  "from": 1,
  "to": 0,
  "from_end": {
    "multiplicity": "1"
  },
  "to_end": {
    "multiplicity": "one"
  }
}
```

### A reversed arrow keeps its endpoint text

```json
{
  "kind": "directed_association",
  "from": 1,
  "to": 0,
  "from_end": {
    "multiplicity": "*"
  },
  "to_end": {
    "multiplicity": "1"
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/class-er/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `CLASS`.
- Block 2 accepted as `CLASS`.
- Block 3 accepted as `SEQUENCE`.
- Block 4 accepted as `SEQUENCE`.
- Block 5 accepted as `CLASS`.
- Block 6 accepted as `CLASS`.
- Block 7 accepted as `CLASS`.
