# PlantUML style cascade inventory

The oracle is PlantUML 1.2026.2 (bb8550d). The inventory uses the pinned
`style/PName.java`, `style/SName.java`, `style/Style.java`,
`svek/PackageStyle.java` and the family connector commands. SVG observations
refer to the shaft when a diagram also contains dashed lifelines or dividers.

| Host | Pinned connector observations | Starting implementation |
| --- | --- | --- |
| Component, Deployment, Use Case | A hyphen shaft is solid. Periods and `dashed` give 7/7. Tildes and `dotted` give 1/3. Equals and `bold` give width 2. `hidden` omits ink. Brackets combine color, pattern and thickness. A trailing `#color` or `#line:color` can set the stroke, with tested `line.dashed` suffixes. | Component carried hidden constraints. |
| Class and Object | The same bracketed and trailing styles. Periods give 7/7, equals stay solid and tildes are rejected. | Class realization used local dash geometry. |
| State | Solid hyphen and the same bracketed shaft styles. A trailing color fills the endpoint written on the right, including a terminal pseudostate. Periods, equals, tildes and compound trailing styles rejected in the tested transitions. | Plain transitions. |
| Sequence | A single hyphen is solid, repeated hyphens and bracketed `dashed` or `dotted` give 2/2. Bracketed `bold` leaves the shaft unchanged. Bracketed hidden keeps the event and drops ink. Explicit `plain`, periods and bracketed thickness rejected. | Hyphen count and bracketed color. |
| Activity | Standalone arrow commands style the next flow. Unmodified, dashed, dotted, bold and hidden flows are accepted. Modern syntax accepts color with a pattern. Legacy syntax also accepts thickness and renders period shafts as 1/3. Modern `plain` and `thickness=` modifiers were rejected. | Implicit and legacy flows. |
| Timing | Both `->` and `-->` give the same shaft. Brackets immediately before the head accept color and the structural keyword list. This renderer consumes the color and keeps its style-defined pattern, thickness and visibility. An extra hyphen after the bracket, punctuation periods and trailing color are rejected. | Plain `->` messages. |

The initial synthetic probes also exercised package containment with
`packageStyle frame`, root font inheritance, stereotype and inline fills,
legacy border color following a style block, named ArchiMate fills, authored
Sequence branch fills and component `MaximumWidth`.

## Disposition by property

The following table covers the pinned `PName` inventory and the relevant
legacy aliases from `FromSkinparamToStyle` and `SkinParam`. “Partial” identifies
a verified subset plus the remaining boundary.

| Property or directive | Consumer and coverage |
| --- | --- |
| `BackGroundColor` and legacy background colors | Partial. Canvas color, element fills, vertical gradients in selected glyphs, explicit transparent element fills, and existing note/label surfaces. The tested ArchiMate colors and Sequence branch backgrounds have SVG and PNG checks. Canvas alpha and additional gradient directions remain open. |
| `LineColor`, legacy arrow color and border color | Partial. Structural, Sequence and behavioral shafts and card outlines. The scoped and flat skinparam forms resolve per property. The tested Component, Class, Deployment, Use Case and State inline forms take a background, line or text channel. Object and Sequence accept the tested single fill and reject compound inline colors in pinned Java. Decorative glyph and compartment lines vary by host. |
| `LineThickness` and legacy arrow/border thickness | Partial. Source-linked widths reach the common SVG/PNG paint path on tested connectors and node outlines. Sequence and Timing keep their separate endpoint decoration behavior. Legacy port and compartment-specific thicknesses remain open. |
| `LineStyle`, legacy `arrowStyle` and `*BorderStyle` | Partial. Numeric dash/gap values reach connector shafts and supported glyph outlines. The tested legacy names `dotted` and `dashed` give 1/1 and 7/7. The legacy name `bold` keeps the effective line width. Bracketed styles and punctuation follow the family observations above. Parallel multi-color strokes, `norank`, `single` and `node` modifiers remain open. |
| `FontColor`, `FontSize`, `FontName`, `FontStyle` and legacy font parameters | Partial. Body and label consumers use winning color and font metrics before layout. Roman, bold and italic styles use the supplied face and available weight axis. Font names select caller-registered faces. CLI output uses its bundled face if no matching face is registered. Separate Class member and label fonts across every glyph remain open. |
| `MaximumWidth`, `MinimumWidth`, `wrapWidth`, `maxMessageSize` | Partial. Structural labels use measured word wrapping. Sequence messages honor the legacy size limit. Positive limits are covered. Java's default thresholds and the negative/code display strategies still vary. |
| `RoundCorner` and legacy `roundCorner` | Partial. Box-shaped structural, Activity and Sequence glyphs and typed UML cards use the authored radius. Custom icon contours vary. |
| `packageStyle` | Partial. The authored `frame` selection has a closed outline and an internal title corner with child containment. `folder` uses the tabbed outline. Other pinned `PackageStyle` values such as `node`, `cloud`, `database`, `card`, `rectangle` and `rect` remain open. |
| `HorizontalAlignment` and `defaultTextAlignment` | Partial. Component label alignment is measured and painted. Other label hosts remain open. |
| `Shadowing`, `DiagonalCorner`, `Padding`, `Margin`, `HeadColor` | Open for general style-block and skinparam use. Applicability depends on the Java glyph or annotation renderer. |
| `HyperLinkColor`, `HyperlinkUnderlineStyle`, `HyperlinkUnderlineThickness` | Open for the styled link consumers. The existing link targets and resource policy still apply. |
| `ShowStereotype` | Open for general style selectors. The visibility and grouping change tracks broader visibility directives. |
| `Image` and `ImagePosition` | Open. Style-driven resources still require a separately defined permission and resource path. |
| `ExportedName` | Open for export metadata. |
| `MarkerShape`, `MarkerSize`, `MarkerColor`, `BarWidth` | Outside the implemented UML families. These properties belong to chart renderers. |

Rules are matched against diagram and element names plus authored stereotypes.
Deployment and Use Case use the pinned `componentDiagram` signature.
For ordinary matching declarations, the later source value wins per property.
Stereotype rules have higher priority. Inline overrides affect the addressed
channels and retain their own origin. Family-specific connector syntax may
select a separate legacy arrow stroke. A legacy `ArrowThickness` supplies
the width for a structural pattern without an explicit bracketed thickness.
A later bracketed pattern or bold modifier resets an earlier bracketed width,
as observed in the pinned renderer.

The connector comparison checks syntax and model origins, semantic endpoint
order, exact stroke colors, dash/gap values and width. It checks ordered hidden
placement with no colored shaft or head, fill pixels in PNG, and differing PNG
ink coverage for solid, dashed and dotted strokes. The same fixture checks
package containment and wrapping on both native and pinned SVG. The
[executable examples](../../tests/plantuml-style-cascade/README.md) include
controls for rejected modifiers and sibling recovery.
