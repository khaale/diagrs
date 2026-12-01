# Nested URL include

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The application supplies two URL snapshots. Relative references keep the URL class.

## Input

Enabled input grants are `urls`.

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m6/url/input.puml)

```plantuml
@startuml
component Existing
!include https://compatibility.example.invalid/fixtures/outer.iuml
Existing --> Child
@enduml
```

[`https://compatibility.example.invalid/fixtures/outer.iuml`](../../../tests/pipeline-consumer/fixtures/m6/url/outer.iuml)

```plantuml
!include nested/child.iuml
```

[`https://compatibility.example.invalid/fixtures/nested/child.iuml`](../../../tests/pipeline-consumer/fixtures/m6/url/child.iuml)

```plantuml
component Child
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Nested URL include, block 1](m6-url-include-block-1.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Resolver calls

```json
[
  {
    "url": "https://compatibility.example.invalid/fixtures/outer.iuml"
  },
  {
    "url": "https://compatibility.example.invalid/fixtures/nested/child.iuml"
  }
]
```

### Nested declaration identity and source

```json
{
  "name": "Child",
  "implicit": false,
  "source_span": {
    "file": "https://compatibility.example.invalid/fixtures/nested/child.iuml"
  }
}
```

</details>
