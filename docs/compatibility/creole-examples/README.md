# PlantUML Creole in diagrs

The reference is Java PlantUML **1.2026.2** (bb8550d). Each pair uses the same
source. The checks compare supported constructs, style and placement, allowing
the two layout engines and font environments to choose their own geometry.

| Fixture | Source | Java SVG | diagrs SVG | diagrs PNG |
| --- | --- | --- | --- | --- |
| Mixed sequence message | [mixed.puml](../../../tests/rich-text/mixed.puml) | [SVG](mixed-upstream.svg) | [SVG](mixed-diagrs.svg) | [PNG](mixed-diagrs.png) |
| Component, title and attached table note | [component.puml](../../../tests/rich-text/component.puml) | [SVG](component-upstream.svg) | [SVG](component-diagrs.svg) | [PNG](component-diagrs.png) |
| Legacy and recovery | [legacy.puml](../../../tests/rich-text/legacy.puml) | [SVG](legacy-upstream.svg) | [SVG](legacy-diagrs.svg) | [PNG](legacy-diagrs.png) |
| Standalone document | [document.puml](../../../tests/rich-text/document.puml) | [SVG](document-upstream.svg) | [SVG](document-diagrs.svg) | [PNG](document-diagrs.png) |
| Multiline participant | [multiline.puml](../../../tests/rich-text/multiline.puml) | [SVG](multiline-upstream.svg) | [SVG](multiline-diagrs.svg) | [PNG](multiline-diagrs.png) |
| Table alignment, headers and borders | [tables.puml](../../../tests/rich-text/tables.puml) | [SVG](tables-upstream.svg) | [SVG](tables-diagrs.svg) | [PNG](tables-diagrs.png) |
| Colored component and attached note | [background.puml, block 1](../../../tests/rich-text/background.puml) | [SVG](background-1-upstream.svg) | [SVG](background-1-diagrs.svg) | [PNG](background-1-diagrs.png) |
| Colored sequence fragment | [background.puml, block 2](../../../tests/rich-text/background.puml) | [SVG](background-2-upstream.svg) | [SVG](background-2-diagrs.svg) | [PNG](background-2-diagrs.png) |

See the [Creole inventory](../plantuml-creole.md) for executable checks
and the boundaries of the verified dialect.
