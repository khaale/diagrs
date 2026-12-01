# Use Case actors and system boundary

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Customer connects to Pay inside Checkout system. Include points from Pay to Verify card, and extend points from Send receipt to Pay.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m7p-use-case/input.puml)

```text
@startuml
actor Customer as CUSTOMER
rectangle "Checkout system" as CHECKOUT {
  usecase Pay as PAY
  usecase "Verify card" as VERIFY
  usecase "Send receipt" as RECEIPT
}
CUSTOMER -- PAY
PAY ..> VERIFY : <<include>>
PAY <.. RECEIPT : <<extend>>
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Use Case actors and system boundary, block 1](m7p-use-case-block-1-upstream-elk.svg)](m7p-use-case-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Use Case actors and system boundary, block 1](m7p-use-case-block-1.svg)](m7p-use-case-block-1.svg)

[PNG export](m7p-use-case-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Use Case actors and system boundary, block 1](m7p-use-case-block-1-upstream.svg)](m7p-use-case-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural.use-case` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Typed family

```json
"diagrs.structural.use-case"
```

### Block 1 completeness

```json
"Complete"
```

### Actor and boundary membership

```json
[
  {
    "kind": "actor",
    "name": "Customer",
    "parent": null
  },
  {
    "kind": "boundary",
    "name": "Checkout system",
    "parent": null
  },
  {
    "kind": "use_case",
    "name": "Pay",
    "parent": 1
  },
  {
    "kind": "use_case",
    "name": "Verify card",
    "parent": 1
  },
  {
    "kind": "use_case",
    "name": "Send receipt",
    "parent": 1
  }
]
```

### Relationship endpoints

```json
[
  {
    "kind": "association",
    "from": 0,
    "to": 2
  },
  {
    "kind": "include",
    "from": 2,
    "to": 3
  },
  {
    "kind": "extend",
    "from": 4,
    "to": 2
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m7p-use-case/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
