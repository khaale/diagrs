# Theme and shared directives in a component diagram

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The Toy theme and local styles yield a green folded note with a pointer to Billing and an outlined legend aligned right. The component retains its normal label styling inside a clickable SVG card. The operations guide appears as a separate inline text link.

## Input

Enabled input grants are `bundled_libraries`.

[`input.puml`](../../../tests/plantuml-baseline/cases/m6-shared-component/input.puml)

```text
@startuml shared-components
!theme toy
title **Billing** components
header Architecture
caption Customer-facing systems
footer Internal documentation
legend right
  This diagram shows the live integration.
endlegend
skinparam component {
  BackgroundColor #f8fafc
  FontColor #243447
}
<style>
componentDiagram {
  .critical {
    BackgroundColor #d6ebfb
  }
}
</style>
left to right direction
together {
  component "Billing service" as Billing <<critical>> [[https://example.invalid/billing Runbook]]
  component Ledger
}
component Unused
hide Unused
Billing --> Ledger : **post**
note right of Billing
  Read the [[https://example.invalid/ops operations guide]].
end note
@enduml
```

Bundled input files are [`<stdlib>/themes/puml-theme-toy.puml`](../../../crates/notations/plantuml/stdlib/themes/puml-theme-toy.puml).

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Theme and shared directives in a component diagram, block 1](m6-shared-component-block-1-upstream-elk.svg)](m6-shared-component-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Theme and shared directives in a component diagram, block 1](m6-shared-component-block-1.svg)](m6-shared-component-block-1.svg)

[PNG export](m6-shared-component-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "labels": [
    {
      "text": "«critical»",
      "fill": "#243447"
    },
    {
      "text": "Billing service",
      "fill": "#243447"
    },
    {
      "text": "Ledger",
      "fill": "#243447"
    },
    {
      "text": "post",
      "fill": "#454645"
    },
    {
      "text": "Read the ",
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
      "text": "Architecture",
      "fill": "#888888"
    },
    {
      "text": "Billing",
      "fill": "#000000"
    },
    {
      "text": " components",
      "fill": "#000000"
    },
    {
      "text": "This diagram shows the live integration.",
      "fill": "#000000"
    },
    {
      "text": "Customer-facing systems",
      "fill": "#000000"
    },
    {
      "text": "Internal documentation",
      "fill": "#888888"
    }
  ]
}
```

</details>

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Theme and shared directives in a component diagram, block 1](m6-shared-component-block-1-upstream.svg)](m6-shared-component-block-1-upstream.svg)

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

### Reviewed declarations

[Reviewed corpus facts](../../../tests/plantuml-baseline/cases/m6-shared-component/expected.json)

```json
{
  "components": {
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
    "text": {
      "value": [
        36,
        52,
        71
      ]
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
    "text": {
      "value": [
        36,
        52,
        71
      ]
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
    "label": "",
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
    "text": "**Billing** components",
    "targets": []
  },
  {
    "kind": "Header",
    "text": "Architecture"
  },
  {
    "kind": "Caption",
    "text": "Customer-facing systems"
  },
  {
    "kind": "Footer",
    "text": "Internal documentation"
  },
  {
    "kind": "Legend",
    "placement": "right",
    "text": "This diagram shows the live integration."
  },
  {
    "kind": "Note",
    "targets": [
      "Billing"
    ],
    "placement": "right"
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
      "start_byte": 459,
      "end_byte": 502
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
      "start_byte": 616,
      "end_byte": 664
    }
  }
]
```

### Hidden entity remains in the model

```json
{
  "name": "Unused"
}
```

### Hidden view entity

```json
[
  "Unused"
]
```

### Authored axis preference

```json
{
  "value": true
}
```

</details>

## Reviewed upstream syntax

The [recorded Java PlantUML 1.2026.2 syntax oracle](../../../tests/plantuml-baseline/cases/m6-shared-component/expected.json) checked the upstream fixture. The diagrs observations above were generated independently.

- Block 1 accepted as `DESCRIPTION`.
