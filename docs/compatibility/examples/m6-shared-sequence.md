# Theme and shared directives in a sequence diagram

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The Toy sequence box has a centered title. Billing keeps its normal participant styling inside a clickable SVG card. The green folded note spans the Billing and Ledger lifelines and contains a separate inline link to the operations guide. The authored hide footbox directive keeps only the top participant cards, and the post label shows the participant group colour underneath.

## Input

Enabled input grants are `bundled_libraries`.

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-shared-sequence/input.puml)

```text
@startuml shared-sequence
!theme toy
title **Billing** sequence
skinparam participant {
  BackgroundColor #f8fafc
}
<style>
sequenceDiagram {
  .critical {
    BackgroundColor #d6ebfb
  }
}
</style>
hide footbox
box "Billing boundary"
participant "Billing service" as Billing <<critical>> [[https://example.invalid/billing Runbook]]
participant Ledger
end box
!pragma teoz true
Billing -> Ledger : **post**
note over Billing, Ledger : See [[https://example.invalid/ops operations guide]].
@enduml
```

Bundled input files are [`<stdlib>/themes/puml-theme-toy.puml`](../../../crates/notations/plantuml/stdlib/themes/puml-theme-toy.puml).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Theme and shared directives in a sequence diagram, block 1](m6-shared-sequence-block-1-upstream.svg)](m6-shared-sequence-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`sequence` layout)

[![diagrs, Theme and shared directives in a sequence diagram, block 1](m6-shared-sequence-block-1.svg)](m6-shared-sequence-block-1.svg)

[PNG export](m6-shared-sequence-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "Billing boundary",
      "fill": "#000000"
    },
    {
      "text": "«critical»",
      "fill": "#ffffff"
    },
    {
      "text": "Billing service",
      "fill": "#ffffff"
    },
    {
      "text": "Ledger",
      "fill": "#ffffff"
    },
    {
      "text": "post",
      "fill": "#1e2a39"
    },
    {
      "text": "See ",
      "fill": "#454645"
    },
    {
      "text": "operations guide",
      "fill": "#004c9e"
    },
    {
      "text": ".",
      "fill": "#454645"
    },
    {
      "text": "Billing",
      "fill": "#000000"
    },
    {
      "text": " sequence",
      "fill": "#000000"
    }
  ]
}
```

</details>

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.sequence` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 status

```json
{
  "completeness": "Complete"
}
```

### Reviewed declarations

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/m6-shared-sequence/expected.json)

```json
{
  "participants": {
    "Billing": {
      "name": "Billing service"
    },
    "Ledger": {
      "name": "Ledger"
    }
  }
}
```

### Only the theme uses the resolver

```json
[
  {
    "bundled_library": "themes/toy"
  }
]
```

### Effective element styling

```json
{
  "Billing": {
    "fill": {
      "value": [
        214,
        235,
        251
      ]
    },
    "stroke": {
      "value": [
        69,
        70,
        69
      ],
      "source_span": {
        "file": "<stdlib>/themes/puml-theme-toy.puml"
      }
    }
  },
  "Ledger": {
    "fill": {
      "value": [
        248,
        250,
        252
      ]
    },
    "stroke": {
      "value": [
        69,
        70,
        69
      ],
      "source_span": {
        "file": "<stdlib>/themes/puml-theme-toy.puml"
      }
    }
  }
}
```

### Theme canvas

```json
{
  "value": [
    221,
    221,
    221
  ],
  "source_span": {
    "file": "<stdlib>/themes/puml-theme-toy.puml"
  }
}
```

### Group membership

```json
[
  {
    "label": "Billing boundary",
    "members": [
      "Billing",
      "Ledger"
    ]
  }
]
```

### Annotations and relationships to their targets

```json
[
  {
    "kind": "Title",
    "text": "**Billing** sequence",
    "targets": []
  },
  {
    "kind": "Note",
    "placement": "over",
    "targets": [
      "Billing",
      "Ledger"
    ]
  }
]
```

### Located markup and links

```json
[
  {
    "kind": "Markup",
    "text": "**"
  },
  {
    "kind": "Markup",
    "text": "**"
  },
  {
    "kind": "Link",
    "owner": "Billing",
    "target": "https://example.invalid/billing",
    "label": "Runbook",
    "source_span": {
      "file": "input.puml",
      "start_byte": 289,
      "end_byte": 332
    }
  },
  {
    "kind": "Markup",
    "text": "**"
  },
  {
    "kind": "Markup",
    "text": "**"
  },
  {
    "kind": "Link",
    "target": "https://example.invalid/ops",
    "label": "operations guide",
    "source_span": {
      "file": "input.puml",
      "start_byte": 439,
      "end_byte": 487
    }
  }
]
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-shared-sequence/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `SEQUENCE`.
