## Boundaries

| Owner | Input and output |
|---|---|
| Notation frontend | Parse the authored dialect in its text context. Retain its own AST, half-open UTF-8 ranges and include or call provenance. Lower effective content to a rich document attached to an occurrence, label or annotation. |
| Core presentation | An ordered document contains blocks and inline content. Blocks express paragraphs, headings, lists, rules, literal/code areas, trees and tables with rows and cells. Inline content carries text, hard breaks, nested style overrides, links and resource references. Expose a deterministic plain-text projection and source associations without a font or layout dependency. |
| Graphics text service | Resolve inherited label style, nested overrides, font faces, glyph fallback and authorized asset dimensions. Given a width constraint, shape and wrap text, measure block contents and retain line boxes, baselines, glyph positions, decorations and link regions. |
| Family presenter and layout adapter | Identify the label occurrence and pass its measured extents to the selected engine. Place the measured content using the engine's returned anchor. If the engine constrains width, use the same text service for remeasurement and paint the result for that width. |
| Scene and exporters | Both outputs paint the same positioned content and use its source associations. SVG can expose permitted link regions. PNG paints the visual appearance. Existing simple labels fit in one paragraph. |

The semantic model continues to own identities and relationships. A linked note may contain a hyperlink inside its text and may also be attached to a component. The text document owns the hyperlink spans. The family presenter owns the attachment, side preference and callout geometry.

## Scope of PlantUML conformance

Inventory each section and variation of the Creole reference, including its appendices, against the pinned Java release. Cover nested emphasis, monospace, strike and wave, escapes, explicit breaks, headings, lists, rules, links, literal/code blocks, tables and trees, Unicode notation, emoji, OpenIconic, sprites and legacy HTML-like forms including font, backgrounds, coloured decorations, sub/superscripts and scaled images. Record the applicable label contexts and Java's literal treatment, diagnostics or recovery. A category earns complete coverage only when all applicable inventory entries have executable evidence. A family without a frontend retains its own coverage status. [PlantUML Creole guide](https://plantuml.com/ru/creole)

## Other frontends

For example, PlantUML `//API//`, a Mermaid flowchart Markdown string containing `*API*`, and a D2 Markdown label containing `*API*` can each lower to the same italic run. The three frontends retain their own delimiters, escaping, line-break behavior and source spans. For acceptance now, use a small consumer-owned adapter for an equivalent Markdown label. When the corresponding production frontends land, verify with real inputs from those dialects. [Mermaid Markdown strings](https://mermaid.js.org/syntax/flowchart.html#markdown-strings) · [D2 text](https://d2lang.com/tour/text/)

## Permissions and compatibility

An analysis client can inspect the authored link target with all grants off. Reading a referenced image uses the existing resource kind, resolver, permissions and budgets. Rendering a hyperlink performs no fetch. SVG link emission allows documented passive target schemes and escapes attribute content. Test safe links and inert handling of executable schemes. Offline native and browser runs use the same pinned fonts and fixture assets.
