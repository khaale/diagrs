# Creole table alignment, headers and borders

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The legend contains left- and right-aligned cells, regular and bold rows, and colored and transparent borders.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/tables.puml)

```text
@startuml
component Ledger
legend
<#lightblue,#transparent>|<r>Debit | Credit |
|<#silver> 8 | <back:lightgreen>4</back> |
| Debits reference amount | Credits equivalent |
<#lightyellow,#blue>|=<r>Total |= Difference |
end legend
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Creole table alignment, headers and borders, block 1](creole-tables-block-1-upstream-elk.svg)](creole-tables-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Creole table alignment, headers and borders, block 1](creole-tables-block-1.svg)](creole-tables-block-1.svg)

[PNG export](creole-tables-block-1.png)

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Creole table alignment, headers and borders, block 1](creole-tables-block-1-upstream.svg)](creole-tables-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Diagram count

```json
1
```

### Block 1 analysis

```json
{
  "completeness": "Complete",
  "family": "diagrs.structural",
  "diagnostics": []
}
```

### Image resolver trace

```json
[]
```

</details>
