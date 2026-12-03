# Port ownership and cross-package relations

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Input, output and bidirectional ports belong to Service. The edge from Billing service reaches Service's output port across package boundaries. Bracketed references reuse one implicit component. Both routes into Events retain their endpoint and show where they join.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m2/ports.puml)

```text
@startuml
package Sales {
  package Internal {
    component "Service" as API <<catalog.service>> {
      portin Input
      portout "Events" as OUT
      port Health
      Input --> OUT
    }
  }
}
package Billing {
  component "Billing service" as BILL <<catalog.service>>
  BILL --> OUT
  BILL --> [Implicit service]
  [Implicit service] --> BILL
}
API --> BILL
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

No image. ELK rendering failed. An error has occured : java.lang.NullPointerException: Cannot invoke "net.sourceforge.plantuml.svek.Cluster.getRectangleArea()" because "this.parent" is null

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Port ownership and cross-package relations, block 1](component-ports-block-1.svg)](component-ports-block-1.svg)

[PNG export](component-ports-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "Sales",
      "fill": "#1e2a39"
    },
    {
      "text": "Internal",
      "fill": "#1e2a39"
    },
    {
      "text": "«catalog.service»",
      "fill": "#1e2a39"
    },
    {
      "text": "Service",
      "fill": "#1e2a39"
    },
    {
      "text": "Billing",
      "fill": "#1e2a39"
    },
    {
      "text": "«catalog.service»",
      "fill": "#1e2a39"
    },
    {
      "text": "Billing service",
      "fill": "#1e2a39"
    },
    {
      "text": "Implicit service",
      "fill": "#1e2a39"
    },
    {
      "text": "Input",
      "fill": "#1e2a39"
    },
    {
      "text": "Events",
      "fill": "#1e2a39"
    },
    {
      "text": "Health",
      "fill": "#1e2a39"
    }
  ],
  "path_fills": [
    "#465b73",
    "#aedae3"
  ]
}
```

</details>

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Port ownership and cross-package relations, block 1](component-ports-block-1-upstream.svg)](component-ports-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Owners and implicit component

```json
{
  "OUT": {
    "name": "Events",
    "kind": "Port(Output)",
    "parent": "API"
  },
  "Input": {
    "kind": "Port(Input)",
    "parent": "API"
  },
  "Health": {
    "kind": "Port(Bidirectional)",
    "parent": "API"
  },
  "Implicit service": {
    "implicit": true,
    "count": 1,
    "parent": "Billing"
  }
}
```

### Resolved cross-package edge

```json
{
  "source": "BILL",
  "target": "OUT"
}
```

</details>
