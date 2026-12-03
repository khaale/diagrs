# C4 definitions loaded with macro calls denied

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The bundled-library and evaluation grants load the same C4 definitions. Each authored call needs the independent macro grant and reports a policy denial. The partial Class model contains no elements or relations.

## Input

Enabled input grants are `bundled_libraries`, `functions_and_expressions`, `conditionals`, `loops`.

[`input.puml`](../../../tests/plantuml-baseline/cases/c4-container/input.puml)

```text
@startuml
!include <C4/C4_Container>
Person(U, "User")
Container(Api, "API", "Rust")
Rel(U, Api, "calls")
@enduml
```

Bundled input files are [`<stdlib>/C4/C4_Container.puml`](../../../crates/notations/plantuml/stdlib/c4/C4_Container.puml), [`<stdlib>/C4/C4_Context.puml`](../../../crates/notations/plantuml/stdlib/c4/C4_Context.puml), [`<stdlib>/C4/C4.puml`](../../../crates/notations/plantuml/stdlib/c4/C4.puml).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, C4 definitions loaded with macro calls denied, block 1](c4-macros-denied-block-1-upstream-elk.svg)](c4-macros-denied-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Partial preview (`elk` layout)

[![diagrs, C4 definitions loaded with macro calls denied, block 1](c4-macros-denied-block-1.svg)](c4-macros-denied-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `PolicyDenied` at `<stdlib>/C4/C4.puml:11945..12042`. PlantUML input permission denied: macros_and_procedures. Authored command `!unquoted procedure Rel($from, $to, $label, $techn="", $descr="", $sprite="", $tags="", $link="")`.
- `PolicyDenied` at `<stdlib>/C4/C4_Context.puml:580..675`. PlantUML input permission denied: macros_and_procedures. Authored command `!unquoted procedure Person($alias, $label, $descr="", $sprite="", $tags="", $link="", $type="")`.
- `Unsupported` at `<stdlib>/C4/C4_Context.puml:1695..1722`. This presentation directive has no structural UML analysis support. Authored command `sprite $person [48x48/16] {`.
- `PolicyDenied` at `<stdlib>/C4/C4_Container.puml:351..474`. PlantUML input permission denied: macros_and_procedures. Authored command `!unquoted procedure Container($alias, $label, $techn="", $descr="", $sprite="", $tags="", $link="", $baseShape="rectangle")`.
- `PolicyDenied` at `<stdlib>/C4/C4_Container.puml:597..724`. PlantUML input permission denied: macros_and_procedures. Authored command `!unquoted procedure Container_Ext($alias, $label, $techn="", $descr="", $sprite="", $tags="", $link="", $baseShape="rectangle")`.
- `PolicyDenied` at `input.puml:37..54`. PlantUML input permission denied: macros_and_procedures. Authored command `Person(U, "User")`.
- `PolicyDenied` at `input.puml:55..84`. PlantUML input permission denied: macros_and_procedures. Authored command `Container(Api, "API", "Rust")`.
- `PolicyDenied` at `input.puml:85..105`. PlantUML input permission denied: macros_and_procedures. Authored command `Rel(U, Api, "calls")`.

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, C4 definitions loaded with macro calls denied, block 1](c4-macros-denied-block-1-upstream.svg)](c4-macros-denied-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structural.class` and 8 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Partial"
}
```

### Transitive bundled resource requests

```json
[
  {
    "bundled_library": "C4/C4_Container"
  },
  {
    "bundled_library": "C4/C4_Context"
  },
  {
    "bundled_library": "C4/C4"
  }
]
```

### Empty Class model

```json
{
  "kind": "class",
  "elements": [],
  "members": [],
  "relations": []
}
```

### Block 1 diagnostic locations

```json
[
  {
    "kind": "PolicyDenied",
    "command": "Person(U, \"User\")",
    "source_span": {
      "file": "input.puml"
    }
  },
  {
    "kind": "PolicyDenied",
    "command": "Container(Api, \"API\", \"Rust\")",
    "source_span": {
      "file": "input.puml"
    }
  },
  {
    "kind": "PolicyDenied",
    "command": "Rel(U, Api, \"calls\")",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/c4-container/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
