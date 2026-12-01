# URL include with default permissions

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

A disabled grant produces a located denial before any resolver request.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m6/url/input.puml)

```text
@startuml
component Existing
!include https://compatibility.example.invalid/fixtures/outer.iuml
Existing --> Child
@enduml
```

[`https://compatibility.example.invalid/fixtures/outer.iuml`](../../../tests/pipeline-consumer/fixtures/m6/url/outer.iuml)

```text
!include nested/child.iuml
```

[`https://compatibility.example.invalid/fixtures/nested/child.iuml`](../../../tests/pipeline-consumer/fixtures/m6/url/child.iuml)

```text
component Child
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

Offline reference using the declared URL snapshots.

No image. Java PlantUML rejected the input at oracle line 0. cannot include nested/child.iuml

**diagrs 0.1.0**

Partial preview (`elk` layout)

[![diagrs, URL include with default permissions, block 1](m6-url-denied-block-1.svg)](m6-url-denied-block-1.svg)

The SVG shows the surviving model. See diagnostics below.

- `PolicyDenied` at `input.puml:29..95`. PlantUML input permission denied: urls. Authored command `!include https://compatibility.example.invalid/fixtures/outer.iuml`.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Partial** with `diagrs.structural` and 1 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 status

```json
{
  "completeness": "Partial"
}
```

### Resolver calls

```json
[]
```

### Located denial

```json
[
  {
    "kind": "PolicyDenied",
    "command": "!include https://compatibility.example.invalid/fixtures/outer.iuml"
  }
]
```

### Reference survives as an implicit endpoint

```json
{
  "name": "Child",
  "implicit": true
}
```

</details>
