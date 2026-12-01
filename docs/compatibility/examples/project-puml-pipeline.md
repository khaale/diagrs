# Project sequence with ordered diagnostic fragments

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The imported pipeline exposes its seven participants and four diagnostic fragments in source order. The opt frame encloses the warning message between the parser self-messages and the parse-error alternative. Each frame spans the lifelines it uses, including those between its endpoints.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/project-puml-pipeline/input.puml)

```text
' Pipeline Sequence: Request flow for `puml render hello.puml`
' Traces source text from User through CLI, preprocessor (include
' resolution + macro expansion), parser, normalizer, renderer, and
' final SVG output.  Diagnostic emission is shown as an opt fragment.
' Self-hosting stress test: 7 participants, alt/opt/loop blocks, notes.

@startuml

participant User
participant CLI
participant Preprocessor
participant Parser
participant Normalizer
participant Renderer
participant Output

User -> CLI : puml hello.puml

note over CLI : resolve --format, --dialect flags

CLI -> Preprocessor : raw source text

Preprocessor -> Preprocessor : scan for !include / !define
Preprocessor -> Preprocessor : resolve file includes
Preprocessor -> Preprocessor : expand macros

alt preprocessor error
  Preprocessor --> CLI : Diagnostic(Error)
  CLI --> User : stderr + exit 1
end

Preprocessor --> CLI : expanded source

CLI -> Parser : expanded source + ParsePipelineOptions

Parser -> Parser : tokenise
Parser -> Parser : build AST nodes

opt parse warnings present
  Parser --> CLI : Diagnostic(Warning)
end

alt parse error
  Parser --> CLI : Diagnostic(Error)
  CLI --> User : stderr + exit 1
end

Parser --> CLI : Document (AST)

CLI -> Normalizer : Document + family hint

Normalizer -> Normalizer : detect diagram family
Normalizer -> Normalizer : resolve participants / lifelines
Normalizer -> Normalizer : apply layout constraints

alt normalizer error
  Normalizer --> CLI : Diagnostic(Error)
  CLI --> User : stderr + exit 1
end

Normalizer --> CLI : NormalizedDocument

CLI -> Renderer : NormalizedDocument + theme + format

Renderer -> Renderer : compute geometry
Renderer -> Renderer : apply skin params
Renderer -> Renderer : emit SVG nodes

Renderer --> CLI : rendered bytes

CLI -> Output : write hello.svg

Output --> User : hello.svg (exit 0)

@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Project sequence with ordered diagnostic fragments, block 1](project-puml-pipeline-block-1-upstream.svg)](project-puml-pipeline-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Project sequence with ordered diagnostic fragments, block 1](project-puml-pipeline-block-1.svg)](project-puml-pipeline-block-1.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Reviewed participants

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/project-puml-pipeline/expected.json)

```json
{
  "User": {
    "name": "User"
  },
  "CLI": {
    "name": "CLI"
  },
  "Preprocessor": {
    "name": "Preprocessor"
  },
  "Parser": {
    "name": "Parser"
  },
  "Normalizer": {
    "name": "Normalizer"
  },
  "Renderer": {
    "name": "Renderer"
  },
  "Output": {
    "name": "Output"
  }
}
```

### Reviewed diagnostic fragments and their messages in source order

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/project-puml-pipeline/expected.json)

```json
[
  {
    "kind": "alt",
    "condition": "preprocessor error",
    "messages": [
      {
        "source": "Preprocessor",
        "target": "CLI",
        "label": "Diagnostic(Error)"
      },
      {
        "source": "CLI",
        "target": "User",
        "label": "stderr + exit 1"
      }
    ]
  },
  {
    "kind": "opt",
    "condition": "parse warnings present",
    "messages": [
      {
        "source": "Parser",
        "target": "CLI",
        "label": "Diagnostic(Warning)"
      }
    ]
  },
  {
    "kind": "alt",
    "condition": "parse error",
    "messages": [
      {
        "source": "Parser",
        "target": "CLI",
        "label": "Diagnostic(Error)"
      },
      {
        "source": "CLI",
        "target": "User",
        "label": "stderr + exit 1"
      }
    ]
  },
  {
    "kind": "alt",
    "condition": "normalizer error",
    "messages": [
      {
        "source": "Normalizer",
        "target": "CLI",
        "label": "Diagnostic(Error)"
      },
      {
        "source": "CLI",
        "target": "User",
        "label": "stderr + exit 1"
      }
    ]
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/project-puml-pipeline/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
