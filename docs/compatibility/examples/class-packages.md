# Nested Class packages

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Invoice belongs to Invoice lifecycle within Billing. A directed, labeled association crosses both package frames to Ledger.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/uml/class-packages.puml)

```text
@startuml
package "Billing" {
  package "Invoice lifecycle" {
    class Invoice {
      -total : Money
      +send()
    }
  }
}
class Ledger
Invoice --> Ledger : posts to
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Nested Class packages, block 1](class-packages-block-1-upstream-elk.svg)](class-packages-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Nested Class packages, block 1](class-packages-block-1.svg)](class-packages-block-1.svg)

[PNG export](class-packages-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Nested Class packages, block 1](class-packages-block-1-upstream.svg)](class-packages-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural.class` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Typed family

```json
"diagrs.structural.class"
```

### Block 1 completeness

```json
"Complete"
```

### Package ancestry

```json
[
  {
    "id": 0,
    "name": "Billing",
    "parent": null
  },
  {
    "id": 1,
    "name": "Invoice lifecycle",
    "parent": 0
  }
]
```

### Classifier membership

```json
[
  {
    "classifier": 0,
    "package": 1
  }
]
```

### Resolved cross-boundary association

```json
{
  "kind": "directed_association",
  "from": 0,
  "to": 1,
  "label": "posts to"
}
```

</details>
