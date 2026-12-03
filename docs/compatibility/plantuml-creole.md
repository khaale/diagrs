# PlantUML Creole compatibility

**Partial.** The executable inventory compares component names and relations,
sequence participants, messages, returns and guards, Activity actions and
guards, shared title, note and legend content, and standalone Creole with Java PlantUML 1.2026.2 (bb8550d).
The [guide probes](../../tests/rich-text/guide-probes.json) record expected
Java runs and applicable positions alongside the paired fixtures. The two
appendices have [26 additional observations](../../tests/rich-text/appendix-expected.json).
The [unified HTML and print gallery](examples/index.html) shows Java SVG alongside
diagrs SVG and native PNG. The structural cases include Java ELK previews. The
standalone source uses Java’s Creole text layout. The [Creole guide](https://plantuml.com/creole)
defines the inventory.

| Guide section or variation | Evidence | Verified scope and boundaries |
| --- | --- | --- |
| Emphasis and style equivalence | Mixed, legacy, background, permutations, sequence delays, [Class and Entity rows](#class-and-entity-member-rows) | Bold, italic, nested bold/italic, monospace, strike, underline and wave. Creole and HTML markup remain inspectable through authored ranges. The `__` shortcut stays literal on structural relations, where the legacy `<u>` tag still underlines. Delay captions retain wave, size, hard breaks and source ranges. Class and Entity members support paired and open legacy tags within each row. |
| Lists | Component note and legend, standalone, participant, appendix | Bullets and numbers through three levels, including ordered depth and numbering. The mixed bullet and numbered case is covered by the appendix fixture. Nested markers inside class/object members can behave differently in Java. |
| Tilde escapes | Legacy, permutations | Tilde protects one recognized character. Three underscores after a tilde leave a literal underscore followed by active underline. The style-equivalence examples include escaped inline monospace, HTML tags and waves written with Unicode code points. More delimiter combinations than the reviewed cases may differ. |
| Headings | Standalone, multiline participant, component note, use-case probe | Four levels have measured heights. The smallest is italic. The exact guide’s multiline use-case label and a component-anchored use-case symbol have paired evidence. |
| Emoji | Legacy, catalog tests, sequence returns, [literal emoji fixture](examples/creole-unicode-emoji.md) | Named and numeric icon lookup, color, monochrome and scale use the pinned JAR catalog. Catalog-backed single code points U+2300 and above in parsed Creole runs and link labels retain their source text and use an em-sized bundled image when the effective font lacks an outline or when U+FE0F requests emoji presentation. The Spring and ETL comparisons cover 17 and 51 placements respectively in each grant mode. Their pinned Java SVG retains every source code point. U+23F1 uses a local stopwatch symbol because the JAR icon catalog lacks it. Joined emoji, flags, modifiers, text-presentation selectors and code points outside the offline inventory follow the font path. |
| Horizontal lines | Component note, participant, appendix | Single, double, heavy, dotted, and titles in rules. The pinned Java SVG renderer throws on rules in standalone `@startcreole`; the executable records the exception. |
| Hyperlinks | Mixed, component, legacy, link probes | Plain addresses, explicit labels and tooltip syntax have Java evidence. Creole markers in a link display label stay literal. Object attachments and inline SVG links retain the HTTPS export policy. Authored targets survive image denial. Java supports triple-bracket class-member links. That rendering path, URL base rewriting and untested URL grammar remain partial. |
| Code | Component note, legacy, standalone | A physical-line `<code>` fence gives literal, monospace content. Inline tags are displayed literally and their contents can still contain active markup. Literal image markup dispatches no resource call. |
| Tables | Component note, table variants, title and class-member probes | Multiple columns, multiline cells, explicitly bold headers, mixed text, links and image cells, row/background/border colors. Left and right alignment, transparent borders and unbolded headers are exercised. The oracle also covers class-member tables and a state diagram title. Their rendering remains pending. |
| Trees | Component note, standalone, class-member and title probes | Indentation determines depth. Markers and nested style use shared measurement. The class compartment and state-title variants have Java evidence. |
| Special characters | Legacy, independent UTF-8 test | Direct Unicode, numeric decimal forms and `<U+…>` lower to visible text. The hex HTML entity form in the legacy fixture remains literal, as in the pinned Java run. Named font faces use the caller's registered fonts. |
| Legacy HTML-like forms | Legacy, component, background, permutations | Font, size, foreground, background, decoration colors, subscript and superscript. Ordered, reversed and spaced font attributes are covered. Same-tag nesting stops at the first closing tag. Crossed or invalid tags preserve literal text and later siblings. Authored backgrounds remain scoped to marked runs. Font family names resolve against explicit faces. |
| Image URL and scale | Component, raster resources, image attributes, artwork, offline HTTPS probe | Local and caller-supplied URL snapshots require their respective grants. PNG, JPEG, GIF, simple static VP8 WebP, and self-contained SVG shapes contribute bounded dimensions. SVG snapshots have a 128 KiB input cap, dimensions up to 1024 px, and limits on XML depth, node count and geometry complexity. The supported shapes use solid paints and bounded transforms. Scripts, stylesheets, links, fonts, DTDs, image references, and general SVG features such as filters and gradients are rejected. Java displays a decode error for the tested `valign` and `vspace` permutations. diagrs supports these as an extension. The CLI and browser URL policy covers text resources and excludes remote image fetches. |
| OpenIconic | Legacy and catalog tests | Inline icons, tint, scale and catalog commands. An unrecognized name produces no visible icon. |
| Sprites | Component and C4 previews, raster resources, artwork, local file sprites | Simple, packed 4-/8-level, and compressed 4-/8-/16-level grayscale sprites, 4096-color palette rows, and inline SVG shapes. Sequence and component fixtures use unquoted relative PNG, JPEG, VP8 WebP and bounded SVG files with the local grant. File sprites use the same decoder as inline images and retain intrinsic color and declaration origins. Java also accepts absolute paths and ZIP entries. The root-scoped snapshot policy excludes archive entries, bundled sprite-file names and general SVG. URLs are unavailable for file sprite declarations in both renderers. |
| Delay and return labels | Sequence delays and colored returns | Rich captions and return labels retain authored ranges. Returns accept opaque CSS color names and three- or six-digit hexadecimal colors, retain simple bracketed call colors when no override is given, and preserve the linked label when the arrow color changes. In Teoz, an internal `& return` shares a row with the preceding message unless a positioned note or delay intervenes. Classic uses a separate row. PlantUML-specific color aliases such as `#business` and translucent colors remain unsupported. Concurrent groups other than Teoz message rows and unsupported external activation forms remain partial. |
| Appendices, lists and horizontal lines | [26 pinned Java observations](../../tests/rich-text/appendix-expected.json), [Activity actions](examples/creole-activity.md), [component shapes](examples/creole-component-shapes.md) | The exact list and rule payloads run in both renderers in Activity, component, deployment-node, use-case-symbol, note and sequence wrappers. The component shape fixture also pairs an anchored deployment node with a use-case symbol. Use-case headings pass as the unchanged standalone guide fixture. The remaining appendix contexts are tracked below. |
| WebP variants | [VP8 inline and file-sprite fixture](examples/creole-webp.md), [decoder and grant checks](../../tests/pipeline-consumer/tests/creole_artwork.rs), [pinned probes](../../tests/rich-text/check.py) | Simple lossy VP8 has paired SVG and native PNG evidence. Snapshots have a 2 MiB input cap, dimensions up to 4096 px and a 16 MiB RGBA output cap. The tested VP8L lossless and VP8X alpha file sprites are rejected by Java and excluded from the bounded VP8 decoder path. VP8 snapshots normalize to inert PNG before measurement. Lossless, extended and animated WebP are outside this resource policy. |
| Creole on Creole | [Standalone document](examples/creole-document.md), [comment and include fixture](../../tests/rich-text/standalone-comments.puml) | `@startcreole` supports block and inline rich documents. The paired fixture removes whole-line and trailing comments, keeps paired inline comment markers with following text, and expands a granted local include inside a code fence. The included line retains its file range and include site. Local and URL grants are tested independently with in-memory snapshots. Includes inside comments, continuation tails and unsupported TIM blocks stay inert. Standalone TIM blocks produce a located unsupported diagnostic. |
| Literal code | [Standalone and attached note fixture](../../tests/rich-text/literal-code.puml) | Code keeps visible markup, indentation, blank rows and source ranges in typed analysis. Code containing link and sprite syntax contributes no references or fetches. The following HTTPS link remains active in SVG. |
| Activity annotations | [Current and legacy fixture](../../tests/rich-text/activity-annotations.puml) | Current Activity paints the first leading note above the start and supports side notes attached to actions and decisions, including floating notes. Legacy leading side notes attach to the start marker and use the existing diagrs Activity leader. A note after `endif` attaches to the decision in current syntax and to the preceding branch action in legacy syntax. Rich titles, notes, legends and action labels share per-diagram sprite declarations. File sprites and inline images use the local grant. |

## Remaining contexts and restrictions

| Classification | Evidence and remaining work |
| --- | --- |
| Pinned oracle limitation | Standalone Creole rules trigger a Java SVG rendering exception in [the standalone rules probe](../../tests/rich-text/document-rules.puml). |
| Family prerequisite | The class-member link, table and tree and the state-title table/tree probes in [the guide inventory](../../tests/rich-text/guide-probes.json) are Java-only. Typed class/object/deployment and State analysis coexist with the component-symbol path, and their full family renderers are pending. The Java-only Gantt, MindMap, nwdiag and WBS appendix cases lack a matching frontend and presenter. Combined use-case/component shape evidence covers the rendered symbol, with standalone use-case family constructs tracked separately. |
| Intentional resource boundary | Default-off independent grants and a caller-supplied snapshot still mediate image reads. Archive entries, absolute file paths, lossless and extended WebP and SVG features outside the bounded shapes subset are excluded. Navigation links remain passive. |

The focused replay requires Pillow and the pinned JAR.

```sh
python3 tests/rich-text/check.py --integration-only --jar "$PLANTUML_JAR" --diagrs "$DIAGRS" --output "$OUTPUT"
```

The check compares actual SVG text, note placement, passive links and sprite
dimensions, and decodes each renderer's PNG. The [graphics-free
consumers](../../tests/pipeline-consumer/tests/) check typed annotations, UTF-8
source ranges, include chains and zero resolver calls for denied or literal
references. The [browser consumer](../../tests/browser-consumer/) checks portable
Activity and standalone syntax, include provenance and WebAssembly rendering.

## Gallery cases

- [Mixed sequence message](examples/creole-mixed.md)
- [Component, title and attached table note](examples/creole-component.md)
- [Legacy tags and recovery](examples/creole-legacy.md)
- [Standalone Creole document](examples/creole-document.md)
- [Multiline participant](examples/creole-multiline.md)
- [Table alignment, headers and borders](examples/creole-tables.md)
- [Authored backgrounds in two diagram blocks](examples/creole-background.md)
- [Raster images and compressed sprites](examples/creole-resources.md)
- [Formatting permutations and recovery](examples/creole-permutations.md)
- [Image alignment and the pinned Java limitation](examples/creole-image-attributes.md)
- [Vector snapshots and sprite encodings](examples/creole-artwork.md)
- [Sequence delays and rich return labels](examples/creole-delay-return.md)
- [Local file sprites in sequence and structural blocks](examples/creole-file-sprites.md)
- [Colored and parallel returns](examples/creole-colored-returns.md)
- [WebP inline and file sprites](examples/creole-webp.md)
- [Activity action lists, rules and guards](examples/creole-activity.md)
- [Creole labels in typed component shapes](examples/creole-component-shapes.md)
- [Literal Unicode emoji in Creole labels](examples/creole-unicode-emoji.md)

## Reproduce

Use the repository's [pinned Java setup](../../tests/plantuml-baseline/README.md).
Build the native CLI and run the paired checks.

```sh
cargo build --locked -p diagrs-cli
python3 tests/rich-text/check.py --jar /path/to/plantuml.jar \
  --diagrs target/debug/diagrs --output /tmp/diagrs-creole-gallery
cargo test --locked -p pipeline-consumer --no-default-features --test rich_text
cargo test --locked -p pipeline-consumer --no-default-features --test creole_inventory
cargo test --locked -p pipeline-consumer --features render,sequence-render --test rich_text
```

The [consumer](../../tests/pipeline-consumer/tests/rich_text.rs) tests
equivalent PlantUML and independently parsed Markdown labels. It checks
different UTF-8 source spans, expansion provenance, typed model identity,
before-layout measurement, and width negotiation with a replacement engine.
The [browser consumer](../../tests/browser-consumer/README.md) compares
SVG run positions, line breaks and normalized image snapshots with native
output. It decodes PNG using the browser's image decoder.

## Starting observation

The unchanged [mixed message](../../tests/rich-text/mixed.puml) at diagrs
`79d6c1d` stripped bold and wave markers, retained the nested italic and strike
markers in visible text, printed the legacy size and color tags, and emitted
no anchor for the message link. Java rendered nested bold/italic, strike, wave,
a red 24 px run, a linked literal label and a hard break.

## Class and Entity member rows

The member fixture was compared in native SVG and PNG with Java PlantUML
**1.2026.2**.
Paired and open legacy emphasis tags style the authored member text. Open tags
end with the row. The next member starts with its own style. Escaped and
unknown tags stay visible, including the escaped tag in a monospace run.
An opening tag at the end of a row with no following text remains literal,
as in `Map<i>`. Explicit `\n` breaks reset the inline style. The reviewed
inline `<br>` spelling remains literal. The analyzer retains member kinds, visibility,
required-field markers, types and parameter facts. Rich runs carry the exact
authored ranges of their text and delimiters.
[Member fixture](../../tests/pipeline-consumer/fixtures/compatibility/composition/class-member-rich-text.puml)

Class and Entity member rows use their natural measured widths by default.
They retain explicit line breaks and respect the authored maximum or wrap
width in diagrs. Rows consisting entirely of asterisks follow the verified
Java behavior. Each group of five contributes one bold asterisk and any
remaining asterisks are displayed literally.

The consumer checks the member occurrences, source ranges, line bounds and
the effects of an authored width. Class legend tables and member anchors
retain their native SVG and PNG output in the comparison fixtures.
[Rendered scene checks](../../tests/pipeline-consumer/tests/uml_render.rs)
