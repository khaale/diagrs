# Creole authored backgrounds on colored materials

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The authored orange run appears on a component, note and sequence frame, while adjacent plain and bold runs show the underlying material.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/background.puml)

```text
@startuml
component "plain <back:orange>marked</back> **Billing**" as Billing #LightBlue
note right of Billing : plain <back:orange>marked</back> **post**
@enduml
@startuml
participant Client
participant Billing
alt Charge
Client -> Billing : plain <back:orange>marked</back> **post**
end
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Creole authored backgrounds on colored materials, block 1](creole-background-block-1-upstream-elk.svg)](creole-background-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Creole authored backgrounds on colored materials, block 1](creole-background-block-1.svg)](creole-background-block-1.svg)

[PNG export](creole-background-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Creole authored backgrounds on colored materials, block 1](creole-background-block-1-upstream.svg)](creole-background-block-1-upstream.svg)

### Block 2

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Creole authored backgrounds on colored materials, block 2](creole-background-block-2-upstream.svg)](creole-background-block-2-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Creole authored backgrounds on colored materials, block 2](creole-background-block-2.svg)](creole-background-block-2.svg)

[PNG export](creole-background-block-2.png)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

- Block 2 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
2
```

### Block 1 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.structural",
  "diagnostics": []
}
```

### Block 2 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.sequence",
  "diagnostics": []
}
```

### Image resolver trace

```json
[]
```

</details>
