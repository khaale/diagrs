# PlantUML style cascade inventory

The oracle is PlantUML 1.2026.2 (bb8550d). The inventory uses the pinned
`style/PName.java`, `style/SName.java`, `style/Style.java`,
`svek/PackageStyle.java` and the family connector commands. SVG observations
refer to the shaft when a diagram also contains dashed lifelines or dividers.

| Host | Pinned connector observations | Starting implementation |
| --- | --- | --- |
| Component, Deployment, Use Case | A hyphen shaft is solid. Periods and `dashed` give 7/7. Tildes and `dotted` give 1/3. Equals and `bold` give width 2. `hidden` omits ink. Brackets combine color, pattern and thickness. A trailing `#color` or `#line:color` can set the stroke, with tested `line.dashed` suffixes. | Component carried hidden constraints. |
| Class and Object | The same bracketed and trailing styles. Periods give 7/7, equals stay solid and tildes are rejected. | Class realization used local dash geometry. |
| State | Solid hyphen and the same bracketed shaft styles. A trailing color fills the endpoint written on the right, including a terminal pseudostate. Periods, equals, tildes and compound trailing styles rejected in the tested transitions. | Plain and directional transitions. [State direction evidence](plantuml-state-input.md) |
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
| `BackGroundColor` and legacy background colors | Partial. Canvas and tested element surfaces use eight-digit RGBA and the four two-stop gradient directions. Solid opacity is compared in both formats. Diagrs preserves gradient stop opacity in both formats. Pinned Java preserves it in PNG and emits opaque stops in SVG. Explicit transparent fills and note and label surfaces retain their tested scopes. The tested ArchiMate colors and Sequence branch backgrounds have SVG and PNG checks. Individual glyphs and secondary surfaces still need coverage. |
| `LineColor`, legacy arrow color and border color | Partial. Structural, Sequence and behavioral shafts and card outlines. The scoped and flat skinparam forms resolve per property. The tested Component, Class, Deployment, Use Case and State inline forms take a background, line or text channel. Object and Sequence accept the tested single fill and reject compound inline colors in pinned Java. Transparent outlines retain the tested fills, labels and node geometry, including package, port, classifier, State, Activity action, Sequence and Timing surfaces and annotations. Transparent connector shafts preserve their event or relation and label. In Component, Class, State and Activity an explicit head color remains visible. Sequence and Timing ignore that separate head property. Inline opaque colors restore the applicable stroke. Eight-digit RGBA strokes retain partial opacity on the tested rectangle, Class, participant, Activity and note outlines. The tests verify bracketed RGBA colors in Component, Class, State, Sequence, Activity and Timing, plus independent Component shaft and head opacity. The shared port junction keeps the connector opacity, and the Sequence activation border honors the inline alpha or restores opaque ink. |
| `LineThickness` and legacy arrow/border thickness | Partial. Source-linked widths reach the common SVG/PNG paint path on tested connectors and node outlines. Sequence and Timing keep their separate endpoint decoration behavior. Class compartment separators follow the card stroke. Pinned Java uses a fixed width on ports and ignores the legacy port thickness setting. The tested port consumes modern line color and retains its fixed 1.5 px solid stroke. Legacy port color and width spellings have no effect in the pinned probe. |
| `LineStyle`, legacy `arrowStyle` and `*BorderStyle` | Partial. Numeric dash/gap values reach connector shafts and supported glyph outlines. The tested legacy names `dotted` and `dashed` give 1/1 and 7/7. The folded note outline and fold consume the tested numeric pattern and width. The legacy name `bold` keeps the effective line width. Bracketed styles and punctuation follow the family observations above. Component, Deployment and Use Case have parallel shafts from the tested semicolon syntax. Pinned Java rejects that syntax in Class and State. The ELK layout engine routes visible structural `norank` links after ranking. The detour check keeps ranked card coordinates fixed and verifies obstacle clearance and label paint. `single` and `node` are accepted in the tested structural hosts without changing ink. Modern Activity consumes a separate stroke and head per parallel track. A hidden track omits both without removing the authored flow. The tests cover default and explicit spacing on straight flows and left, right and downward bends, including reversed paint order for a downward-to-right turn. Activity guard labels clear the painted bundle. Diagrs limits spacing at short bends when the requested spacing would reverse a track. A custom-layout probe verifies perpendicular spacing and authored widths on a nearly vertical diagonal route. |
| `FontColor`, `FontSize`, `FontName`, `FontStyle` and legacy font parameters | Partial. Body and label consumers use winning color and font metrics before layout. Roman, bold and italic styles use the supplied face and available weight axis. Font names select caller-registered faces. CLI output uses its bundled face if no matching face is registered. Class headings and member rows honor distinct scoped fonts and paint. The Object attribute alias participates in the object font cascade. Eight-digit RGBA and transparent font color preserve measurement. The tested plain and rich labels render partial glyph opacity in both exporters. A rich inline opaque color restores its own ink. Additional label hosts remain open. |
| `MaximumWidth`, `MinimumWidth`, `wrapWidth`, `maxMessageSize` | Partial. Structural labels use measured word wrapping. Sequence messages honor the legacy size limit. `MinClassWidth` applies to the tested Class, Object, Component, Activity action, Sequence participant and collections cards. The tested simple State and Sequence actor ignore it. Modern `MinimumWidth` accepts a fractional minimum, and zero or a negative value cancels the inherited minimum. Signed integer wrap limits use their absolute width. The tests cover the no-limit treatment of fractional values. Java's default thresholds and code display strategies still vary. |
| `RoundCorner` and legacy `roundCorner` | Partial. Box-shaped structural, Activity and Sequence glyphs and typed UML cards use the authored radius. Title and caption frames also apply it. An explicit zero keeps rectangle package corners square. The tested folded note keeps its original corners in pinned Java. Other custom contours vary. |
| `packageStyle` | Verified for Component and Class enclosures. `frame` and `folder` have their own heading contours. `node`, `cloud`, `database`, `card`, `rectangle` and `rect` paint their corresponding enclosures. Both families resolve `group`. Component matches the selected shape and resolves `package` on the folder. Class resolves `package` on all of these enclosures. For nonempty packages, the test renders children and omits the enclosure and title with `agent`, `storage`, `component1`, `component2` and `artifact`. Pinned Java produces this output but can also report a cluster-renderer exception. Empty packages with these values can produce a Java crash image. Diagrs omits the enclosure and preserves semantic containment. An unknown value uses the folder. |
| `HorizontalAlignment` and `defaultTextAlignment` | Partial. Component, Activity actions and Sequence participant labels use the alignment of measured lines. Sequence participant alignment follows declaration order between the style property and the legacy setting. Activity uses the legacy setting for its lines when present. Pinned Class headings ignore that legacy setting. The shared note and typed UML label paths also consume alignment. Sequence message labels honor left, center, right, and placement relative to the written first endpoint or the arrow direction. Authored placement uses the facing ends of the route, including external rails and clearance for activation bars and newly created participants. The relative modes keep multiline text left-aligned. The pinned cases include reversed declarations, arrows with heads at both ends and generated returns. Sequence message alignment follows declaration order for `defaultTextAlignment`, the scoped and flat `SequenceMessageAlignment` spellings, and the style setting. Other label hosts still need comparison. |
| `Shadowing` | Partial. Authored shadows reach the tested structural rectangle, Class, Object, State, Activity action and initial/final markers, Sequence participant and note. Large shadows grow the viewport so the shadow remains visible. The legacy boolean switch and the modern numeric property follow separate pinned value rules. Boundary consumption varies by glyph. |
| `DiagonalCorner` | Partial. Chamfers on structural rectangles, rectangular packages, Use Case system boundaries and Sequence participant cards. The pinned probes left the Class card, frame package and card package unchanged. |
| `Padding`, `Margin` | Partial. Title, caption and legend honor clockwise insets. Activity actions use padding and minimum width in measurement. The default pinned Activity box ignores margin. |
| `HeadColor` | Verified for Component, Class, State and Activity. Transparent head ink keeps the shaft and suppresses the head. Bracketed color restores head ink on structural links. The pinned Sequence and Timing arrow probes showed no effect from `HeadColor`. |
| `HyperLinkColor`, `HyperlinkUnderlineStyle`, `HyperlinkUnderlineThickness` | Partial. Styled arrow links in Sequence, State and Timing, Activity labels and notes. SVG confirms color and the native stroke values. PNG distinguishes width and dash from the baseline. The legacy `HyperlinkUnderline` switch toggles the line. Pinned Java ignores the legacy `HyperlinkUnderlineStyle` and `HyperlinkUnderlineThickness` spellings. The existing link targets and resource policy still apply. The linked text and underline share the winning RGBA opacity. Transparent link paint keeps the label measurement and destination. |
| `ShowStereotype` | Verified in scoped Sequence participant labels. Pinned Java reads this property in the shared textual Sequence component. Toggling it leaves literal guillemet text unchanged in the tested arrows, dividers, delays, group headers, box headings, notes and references. Diagram visibility commands belong to Visibility and Grouping. |
| `Image` and `ImagePosition` | Declared by the pinned enum. The pinned Java sources have no style-property reader for either name. Adding both properties at root left SVG unchanged in eight implemented diagram hosts. Actual image and URL resolution belongs to the existing sprite, rich-text and URL resource changes. |
| `ExportedName` | Declared by the pinned enum. The pinned Java sources have no lookup or export consumer. Adding the property at root left SVG unchanged in eight implemented diagram hosts. |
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


## Structural heading and interface styles

Description-family leaf surfaces use the symbol's `title` signature.
An unaliased label also uses its title font. For an aliased label, the
surface uses the title signature and the visible description uses the
ordinary symbol font. This is verified in Component, Deployment and Use
Case. Component container captions and Class package headings use their
heading roles independently of the surrounding contour. State uses
`state title` typography on both ordinary and composite declarations, and
the narrower tested `state composite title` selector leaves those
labels unchanged. Class `header.MaximumWidth` wraps its heading while
leaving the member text intact. Component interface sizing uses the
authored minimum for the label envelope in ELK and keeps the measured
circle diameter and endpoint associations. Wide compound headings reserve
space inside the contour and canvas, including in the presence of a sibling.
The [component style precedence example](examples/component-styles.md) shows
how matching selectors combine fill and font settings across nested packages.

## Sequence style hosts

The public fixtures cover separate lifeline and delay strokes, delay text,
activation fill and shadow, participant boxes and their headings, and the frame,
operator tab and guard text of a fragment. Pinned Java keeps activation outlines
solid at width 1 even when that scope supplies a width or dash pattern. Inline
activation and branch fills retain their precedence. Frames and operator tabs
use independent paint. The frame corner value also rounds the top-left corner
of the operator tab. The tested branch separator uses the frame's line color
and keeps its 1 px width and 2/2 pattern. The legacy group background applies to the
operator tab, and the legacy group border applies to both the frame and tab.
Pinned box headings, guards and delay captions ignore `MaximumWidth`. Guards
also keep their left alignment. Legacy lifeline and delay aliases have direct
controls.

## Timing style hosts

Timing declarations inherit title typography from `timingDiagram`. The
`robust` and `concise` selectors style state labels and the corresponding
trace or ribbon. Both consume authored stroke color, width and dash. Concise
ribbons also consume fill. The `timeline` selector sets the axis and ticks,
including its measured font. `timegrid` consumes line color and retains the
pinned 0.5 px width and 3/5 pattern. The ruler paints over the frame, and a
styled declaration-only timeline renders a zero tick without a model event.
The tested Timing labels ignore authored `MaximumWidth` while the layout API
can still supply measured widths. The unrelated `lifeline` selector has
no effect on the tested Timing roles. Scoped Timing styles use modern selectors
and inherit the tested global default font parameters. Synthetic cases check SVG paint, raster
colors, increased measured font size and unchanged model and origin output.

## Standalone data style hosts

Standalone JSON uses `jsonDiagram` styles for the canvas and inherited font.
The `node`, `header`, `separator` and `arrow` selectors provide scoped node
surfaces and corners, measured wrapping, key typography, row separators and
connectors to nested containers. Synthetic array indices retain their
ordinary style. Standalone Files consumes `filesDiagram` typography and the root
canvas color. The tested Files family background and line color leave the
drawing unchanged. The tested legacy default font and background aliases
also leave both standalone renderers unchanged. Synthetic examples compare
SVG and PNG paint and measurement. Portable inspection verifies unchanged
entry and value ranges with styles and recovery of a valid sibling block.

## Denied C4 gallery baseline

The public `c4-include-denied` analysis gallery case fails the expected null model
assertion at both `3403426` and `f6af560`. The observer denies the include, records
no resource requests and returns an empty partial Sequence model with a located
policy-denied diagnostic and three unsupported macro calls. The style change
preserves that behavior.


The existing dense architecture consumer test also reproduces at `f6af560`.
Its package-style diagnostic assertion expects one diagnostic and receives none.
With that assertion adjusted in a temporary copy, the same route exceeds its
bend budget before and after the style changes. The public CLI SVG for the
architecture fixture is byte-identical across those revisions.


Activity `end` uses a cross, while `stop` uses a ring and dot. The terminal
declarations retain the same semantic End node and flow endpoints. Modern
circle selectors and the tested legacy start, stop and end colors affect those
markers.

State uses `circle start` for the filled initial marker and `circle end` for
the final ring and dot. Both consume authored fill, outline and shadow. The
final dot keeps its fixed 1 px solid outline, and an inline endpoint color
overrides its fill. Model endpoints and their authored ranges are unchanged.

## Remaining host boundaries

Scope properties on an existing glyph independently of recognition of new
PlantUML commands. Unimplemented annotation syntax belongs to
[Complete PlantUML Annotations](../../openspec/changes/complete-plantuml-annotations/proposal.md).
Image fetching and sprite artwork stay under the existing resource changes.
Existing Creole foreground color tags retain inline glyph opacity.
The verified stage covers the entries and examples recorded above. The
[style authoring and hosts follow-up](../../openspec/changes/complete-plantuml-style-authoring-and-hosts/proposal.md)
holds the confirmed gaps in compact stylesheet statements and variables,
scoped stereotype typography and State composite body paint. The follow-up
records original reproductions and visible acceptance criteria.

The prior portable native smoke has stale layout inventory and Class schema
identifier assertions. With those two assertions updated in a temporary
test copy, inspection, recovery, strict checks and selected SVG/PNG cases pass.
The pinned replay retained 135 of 135 prior successes, all 88 checkpoint and
all 63 historical successes. It rendered 136 of 305 cases in total. Ordered
batch output matched the corresponding singleton SVG bytes.
