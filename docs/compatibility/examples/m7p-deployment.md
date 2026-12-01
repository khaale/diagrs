# Deployment nodes and artifacts

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Worker node is nested in Cloud. The TLS connector runs from checkout.wasm to orders.db in Data center.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/m7p-deployment/input.puml)

```text
@startuml
node Cloud as CLOUD {
  node "Worker node" as WORKER {
    artifact "checkout.wasm" as APP
  }
}
node "Data center" as STORE {
  artifact "orders.db" as DB
}
APP --> DB : TLS
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Deployment nodes and artifacts, block 1](m7p-deployment-block-1-upstream-elk.svg)](m7p-deployment-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Deployment nodes and artifacts, block 1](m7p-deployment-block-1.svg)](m7p-deployment-block-1.svg)

[PNG export](m7p-deployment-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Deployment nodes and artifacts, block 1](m7p-deployment-block-1-upstream.svg)](m7p-deployment-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural.deployment` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Typed family

```json
"diagrs.structural.deployment"
```

### Block 1 completeness

```json
"Complete"
```

### Node and artifact containment

```json
[
  {
    "kind": "node",
    "name": "Cloud",
    "parent": null
  },
  {
    "kind": "node",
    "name": "Worker node",
    "parent": 0
  },
  {
    "kind": "artifact",
    "name": "checkout.wasm",
    "parent": 1
  },
  {
    "kind": "node",
    "name": "Data center",
    "parent": null
  },
  {
    "kind": "artifact",
    "name": "orders.db",
    "parent": 3
  }
]
```

### TLS connection

```json
{
  "kind": "directed_connection",
  "from": 2,
  "to": 4,
  "label": "TLS"
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m7p-deployment/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
