# Creole formatting permutations

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

An attached note shows equivalent markup, delimiter escapes, nested and crossed styles, font attribute order, named colors, and malformed markup recovery.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/permutations.puml)

```text
@startuml
component "Escaped ~___underlined__" as Left
component "Plain" as Right
title <font color = "blue" size = "20">Permuted</font>
Left --> Right : **bold //italic//**
note right of Left
""~<b>literal</b>"" ""~**literal**"" ""<U+007E><U+007E>waved<U+007E><U+007E>""
<font color=red size=18>before <b>nested</b> after</font>
<font color=red><font color=blue>inside</font> outside</font>
<color red>SpaceColor</color> <font monospaced>SpaceFont</font>
<u:#00aaff>Underline</u> <s:#ff8800>Strike</s> <w:#AA33CC>Wave</w>
<b>First <i>Second</b> Third</i>
<b nonsense>Invalid</b> **Recovered**
end note
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Creole formatting permutations, block 1](creole-permutations-block-1-upstream-elk.svg)](creole-permutations-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Creole formatting permutations, block 1](creole-permutations-block-1.svg)](creole-permutations-block-1.svg)

[PNG export](creole-permutations-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": []
}
```

</details>

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Creole formatting permutations, block 1](creole-permutations-block-1-upstream.svg)](creole-permutations-block-1-upstream.svg)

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
