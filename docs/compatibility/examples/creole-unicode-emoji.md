# Literal Unicode emoji in Creole labels

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

The Spring and ETL code points appear in a title, cards, and a styled note. The shared text path measures offline artwork when a font outline is unavailable. The note links an emoji without a resource grant.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/unicode-emoji.puml)

```text
@startuml
title 🌱 **Literal emoji**
component "🎯 💼 📦 ⚙️ 🔒" as Spring
component "💾 📚 🔌 🏗️ 📄 📬 ⚡" as Support
component "🐍 📊 🗄️ ☁️ 🌐 📈 ⏱️" as Data
component "🔄 📥 🐘 🐼 🧹 🔀 📐 🔗 📤" as Process
component "🏠 ⚠️ 📝 📧 ✅ 🔍 📜 🚨 📋 🔖" as Output
Spring --> Support
Support --> Data
Data --> Process
Process --> Output
note right of Data : **Visible** <size:20>⏱️</size> beside text [[https://example.test/guide 🌱]]
@enduml
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d) · ELK**

[![Java PlantUML ELK, Literal Unicode emoji in Creole labels, block 1](creole-unicode-emoji-block-1-upstream-elk.svg)](creole-unicode-emoji-block-1-upstream-elk.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Literal Unicode emoji in Creole labels, block 1](creole-unicode-emoji-block-1.svg)](creole-unicode-emoji-block-1.svg)

[PNG export](creole-unicode-emoji-block-1.png)

<details>
<summary>Verified SVG observations</summary>

```json
{
  "links": [
    "https://example.test/guide"
  ]
}
```

</details>

**Java PlantUML 1.2026.2 (bb8550d) · Conventional**

[![Java PlantUML, Literal Unicode emoji in Creole labels, block 1](creole-unicode-emoji-block-1-upstream.svg)](creole-unicode-emoji-block-1-upstream.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block 1 analysis

```json
{
  "family": "diagrs.structural",
  "completeness": "Complete",
  "diagnostics": []
}
```

### No resource requests

```json
[]
```

</details>
