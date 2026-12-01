# Project architecture inventory

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The imported project diagram retains the reviewed component and relation facts. The skinparam directive produces a coverage diagnostic, so the inventory remains partial.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/project-puml-architecture/input.puml)

```text
' Architecture Overview: PUML high-level component diagram
' Simplified overview tuned for readable generated output.

@startuml

skinparam packageStyle frame

package "Transports" {
  component [CLI] as CLI
  component [LSP] as LSP
  component [WASM] as WASM
}

package "Frontends" {
  component [Adapters] as AdaptersComp
}

package "Shared Services" {
  component [Preprocessor] as Preproc
  component [Language Service] as LangSvc
  component [Diagnostics + Theme] as RenderSupport
}

package "Pipeline Core" {
  component [Parser] as Parser
  component [AST] as AST
  component [Normalizer] as Normalizer
  component [Renderer] as Renderer
}

package "Output Formats" {
  component [SVG / PNG / Text] as Outputs
}

CLI --> AdaptersComp
CLI --> Preproc
LSP --> LangSvc
WASM --> LangSvc

AdaptersComp --> Parser
Preproc --> Parser
LangSvc --> Parser
LangSvc --> RenderSupport
RenderSupport --> Renderer

Parser --> AST
AST --> Normalizer
Normalizer --> Renderer
Renderer --> Outputs

@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Project architecture inventory, block 1](project-puml-architecture-block-1-upstream-elk.svg)](project-puml-architecture-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Partial preview (`elk` layout)

[![diagrs, Project architecture inventory, block 1](project-puml-architecture-block-1.svg)](project-puml-architecture-block-1.svg)

[PNG export](project-puml-architecture-block-1.png)

The SVG shows the surviving model. See diagnostics below.

- `Unsupported` at `input.puml:130..158`. Unsupported structural shape skin parameter. Authored command `skinparam packageStyle frame`.

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Project architecture inventory, block 1](project-puml-architecture-block-1-upstream.svg)](project-puml-architecture-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structural` and 1 diagnostic(s).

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

### Reviewed analysis

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/project-puml-architecture/expected.json)

```json
{
  "model": {
    "components": {
      "CLI": {
        "name": "CLI",
        "parent": "Transports"
      },
      "LSP": {
        "name": "LSP",
        "parent": "Transports"
      },
      "WASM": {
        "name": "WASM",
        "parent": "Transports"
      },
      "AdaptersComp": {
        "name": "Adapters",
        "parent": "Frontends"
      },
      "Preproc": {
        "name": "Preprocessor",
        "parent": "Shared Services"
      },
      "LangSvc": {
        "name": "Language Service",
        "parent": "Shared Services"
      },
      "RenderSupport": {
        "name": "Diagnostics + Theme",
        "parent": "Shared Services"
      },
      "Parser": {
        "name": "Parser",
        "parent": "Pipeline Core"
      },
      "AST": {
        "name": "AST",
        "parent": "Pipeline Core"
      },
      "Normalizer": {
        "name": "Normalizer",
        "parent": "Pipeline Core"
      },
      "Renderer": {
        "name": "Renderer",
        "parent": "Pipeline Core"
      },
      "Outputs": {
        "name": "SVG / PNG / Text",
        "parent": "Output Formats"
      }
    },
    "edges": {
      "CLI -> AdaptersComp": {
        "source": "CLI",
        "target": "AdaptersComp"
      },
      "AdaptersComp -> Parser": {
        "source": "AdaptersComp",
        "target": "Parser"
      },
      "LangSvc -> RenderSupport": {
        "source": "LangSvc",
        "target": "RenderSupport"
      },
      "Parser -> AST": {
        "source": "Parser",
        "target": "AST"
      },
      "Renderer -> Outputs": {
        "source": "Renderer",
        "target": "Outputs"
      }
    }
  }
}
```

### Block 1 diagnostic locations

```json
[
  {
    "kind": "Unsupported",
    "command": "skinparam packageStyle frame",
    "source_span": {
      "file": "input.puml"
    }
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/project-puml-architecture/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
