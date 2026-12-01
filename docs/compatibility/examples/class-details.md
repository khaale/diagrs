# Class compartments and signatures

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Classifier headers, enum literals, visibility, parameters and inheritance. Two later blocks show how supported members survive unsupported signatures.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/class-details/input.puml)

```text
@startuml inventory
enum Options {
  One
  Two
}
abstract class Contract {
  -count : Integer
  #caption : String
  ~enabled : Boolean
  +lookup(key : String, quantité : Integer) : Result
  reset()
}
class Concrete
Concrete --|> Contract
@enduml

@startuml recovery
abstract class Catalog {
  +before()
  +find(key : Map<String, Item>) : Item
  +broken(c : Char = '{')
  +after(Item item) : Result
}
@enduml

@startuml interface-first
interface First {
  +before()
  +broken(c : Char = '{')
  +after()
}
abstract class Last
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class compartments and signatures, block 1](class-details-block-1-upstream-elk.svg)](class-details-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Class compartments and signatures, block 1](class-details-block-1.svg)](class-details-block-1.svg)

[PNG export](class-details-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class compartments and signatures, block 1](class-details-block-1-upstream.svg)](class-details-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class compartments and signatures, block 2](class-details-block-2-upstream-elk.svg)](class-details-block-2-upstream-elk.svg)

**diagrs 0.1.0**

Partial preview (`elk` layout)

[![diagrs, Class compartments and signatures, block 2](class-details-block-2.svg)](class-details-block-2.svg)

[PNG export](class-details-block-2.png)

The SVG shows the surviving model. See diagnostics below.

- `Unsupported` at `input.puml:306..343`. Command is outside the structural UML subset. Authored command `+find(key : Map<String, Item>) : Item`.
- `Unsupported` at `input.puml:346..369`. Command is outside the structural UML subset. Authored command `+broken(c : Char = '{')`.

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class compartments and signatures, block 2](class-details-block-2-upstream.svg)](class-details-block-2-upstream.svg)

### Block 3

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Class compartments and signatures, block 3](class-details-block-3-upstream-elk.svg)](class-details-block-3-upstream-elk.svg)

**diagrs 0.1.0**

Partial preview (`elk` layout)

[![diagrs, Class compartments and signatures, block 3](class-details-block-3.svg)](class-details-block-3.svg)

[PNG export](class-details-block-3.png)

The SVG shows the surviving model. See diagnostics below.

- `Unsupported` at `input.puml:468..491`. Command is outside the structural UML subset. Authored command `+broken(c : Char = '{')`.

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Class compartments and signatures, block 3](class-details-block-3-upstream.svg)](class-details-block-3-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

- Block 2 is **Partial** with `diagrs.structural.class` and 2 diagnostic(s).

- Block 3 is **Partial** with `diagrs.structural.class` and 1 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
3
```

### Typed family

```json
"diagrs.structural.class"
```

### Block 1 completeness

```json
"Complete"
```

### Ordered operation signature

```json
{
  "owner": 1,
  "kind": "operation",
  "name": "lookup",
  "visibility": "public",
  "type_name": "Result",
  "parameters": [
    {
      "name": "key",
      "type_name": "String"
    },
    {
      "name": "quantité",
      "type_name": "Integer"
    }
  ]
}
```

### Inheritance endpoints

```json
{
  "kind": "inheritance",
  "to": 1,
  "from": 2
}
```

### Recovered block status

```json
"Partial"
```

### First unsupported signature location

```json
"+find(key : Map<String, Item>) : Item"
```

### Interface-first block status

```json
"Partial"
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/class-details/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `CLASS`.
- Block 2 accepted as `CLASS`.
- Block 3 accepted as `CLASS`.
