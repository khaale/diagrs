# Sequence alternatives and aliases

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Declared aliases resolve to the same identities across the two branches. The branch messages preserve their Cyrillic labels and activation changes.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/plantuml-baseline/cases/sequence-branches/input.puml)

```text
@startuml
participant "Клиент" as C
participant "Сервис" as S
alt есть заказ
  C -> S ++ : найти
  S --> C -- : найден
else пусто
  C -> C : создать
end
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Sequence alternatives and aliases, block 1](sequence-branches-block-1-upstream.svg)](sequence-branches-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Sequence alternatives and aliases, block 1](sequence-branches-block-1.svg)](sequence-branches-block-1.svg)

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
  "completeness": "Complete",
  "diagnostics": []
}
```

### Reviewed analysis

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/sequence-branches/expected.json)

```json
{
  "model": {
    "participants": {
      "C": {
        "name": "Клиент"
      },
      "S": {
        "name": "Сервис"
      }
    },
    "branches": {
      "есть заказ": {
        "messages": [
          {
            "source": "C",
            "target": "S",
            "label": "найти",
            "activates": "S"
          },
          {
            "source": "S",
            "target": "C",
            "label": "найден",
            "deactivates": "S"
          }
        ]
      },
      "пусто": {
        "messages": [
          {
            "source": "C",
            "target": "C",
            "label": "создать"
          }
        ]
      }
    }
  }
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/sequence-branches/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
