# Standalone Creole document

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Styled paragraphs, headings, lists, trees and literal code share the built-in text pipeline. Java classifies the source as Other (Creole) and uses text layout.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/rich-text/document.puml)

```text
@startcreole
= Release notes
== Levels
=== Details
==== Small print

The **service** speaks //Creole//.
* Item
** Subitem
# One
## Nested
# Two
|_ Parent
  |_ Child
<code>
<color:red>text</color>
</code>
@endcreole
```

## Rendered comparison

See [reference provenance](upstream-previews.json) for fixture digests, the pinned JAR and rendering environment. The two renderers can use different orientations and geometry.

### Block 1

**Java PlantUML 1.2026.2 (bb8550d)**

[![Java PlantUML, Standalone Creole document, block 1](creole-document-block-1-upstream.svg)](creole-document-block-1-upstream.svg)

**diagrs 0.1.0**

Preview (`elk` layout)

[![diagrs, Standalone Creole document, block 1](creole-document-block-1.svg)](creole-document-block-1.svg)

[PNG export](creole-document-block-1.png)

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
