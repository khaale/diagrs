# Composite State transitions

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Session encloses Idle, Active, and its initial and final symbols. The open transition shows the guard and action.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/state-transitions/input.puml)

```text
@startuml
state Session {
  state Idle
  state Active
  [*] --> Idle
  Idle --> Active : open [allowed] / audit
  Active --> [*] : close
}
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Composite State transitions, block 1](state-transitions-block-1-upstream.svg)](state-transitions-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Composite State transitions, block 1](state-transitions-block-1.svg)](state-transitions-block-1.svg)

[PNG export](state-transitions-block-1.png)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.state` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Typed family

```json
"diagrs.state"
```

### Block 1 completeness

```json
"Complete"
```

### Composite membership

```json
[
  {
    "name": "Session",
    "parent": null
  },
  {
    "name": "Idle",
    "parent": 0
  },
  {
    "name": "Active",
    "parent": 0
  }
]
```

### Directed transitions and scoped terminals

```json
[
  {
    "from": {
      "kind": "initial",
      "scope": 0
    },
    "to": {
      "kind": "state",
      "id": 1
    }
  },
  {
    "from": {
      "kind": "state",
      "id": 1
    },
    "to": {
      "kind": "state",
      "id": 2
    },
    "event": "open",
    "guard": "allowed",
    "action": "audit"
  },
  {
    "from": {
      "kind": "state",
      "id": 2
    },
    "to": {
      "kind": "final",
      "scope": 0
    },
    "event": "close"
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/state-transitions/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `STATE`.
