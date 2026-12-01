# Object instances and fields

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The Café cart instance shows a total and an explicitly empty coupon. The labeled link connects it to Order #1.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m7p-object/input.puml)

```text
@startuml
object "Café cart" as CART {
  total = 19.50
  coupon =
}
object "Order #1" as ORDER
CART -- ORDER : checks out
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Object instances and fields, block 1](m7p-object-block-1-upstream-elk.svg)](m7p-object-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Object instances and fields, block 1](m7p-object-block-1.svg)](m7p-object-block-1.svg)

[PNG export](m7p-object-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Object instances and fields, block 1](m7p-object-block-1-upstream.svg)](m7p-object-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural.object` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Typed family

```json
"diagrs.structural.object"
```

### Block 1 completeness

```json
"Complete"
```

### Instance fields

```json
[
  {
    "owner": 0,
    "name": "total",
    "value": "19.50"
  },
  {
    "owner": 0,
    "name": "coupon",
    "value": ""
  }
]
```

### Labeled link

```json
{
  "kind": "link",
  "from": 0,
  "to": 1,
  "label": "checks out"
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m7p-object/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `CLASS`.
