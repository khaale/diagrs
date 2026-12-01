# PlantUML Creole compatibility

**Partial.** The executable inventory compares component names and relations,
sequence participants, messages, returns and guards, shared title, note and legend
content, and standalone Creole with Java PlantUML 1.2026.2 (bb8550d).
The [guide probes](../../tests/rich-text/guide-probes.json) record expected
Java runs and applicable positions alongside the paired fixtures. The two
appendices have [26 additional observations](../../tests/rich-text/appendix-expected.json).
The [unified HTML and print gallery](examples/index.html) shows Java SVG alongside
diagrs SVG and native PNG. The structural cases include Java ELK previews. The
standalone source uses Java’s Creole text layout. The [Creole guide](https://plantuml.com/creole)
defines the inventory.

| Guide section or variation | Evidence | Verified scope and boundaries |
| --- | --- | --- |
| Emphasis and style equivalence | Mixed, legacy, background, permutations, sequence delays | Bold, italic, nested bold/italic, monospace, strike, underline and wave. Creole and HTML markup remain inspectable through authored ranges. The `__` shortcut stays literal on structural relations, where the legacy `<u>` tag still underlines. Delay captions retain wave, size, hard breaks and source ranges. |
| Lists | Component note and legend, standalone, participant, appendix | Bullets and numbers through three levels, including ordered depth and numbering. The mixed bullet and numbered case is covered by the appendix fixture. Nested markers inside class/object members can behave differently in Java. |
| Tilde escapes | Legacy, permutations | Tilde protects one recognized character. Three underscores after a tilde leave a literal underscore followed by active underline. The style-equivalence examples include escaped inline monospace, HTML tags and waves written with Unicode code points. More delimiter combinations than the reviewed cases may differ. |
| Headings | Standalone, multiline participant, component note, use-case probe | Four levels have measured heights. The smallest is italic. The use-case label has Java evidence and awaits a diagrs presenter. |
| Emoji | Legacy, catalog tests, sequence returns | Named and numeric icon lookup, original color, recoloring, monochrome and scaling forms. The offline catalog is derived from the exact JAR. Unicode blocks 26, 27, 1F3, 1F4, 1F5, 1F6 and 1F9 have analysis and paired SVG checks. Unknown emoji uses a placeholder. A `return` label uses the same rich-text path as an explicit message. |
| Horizontal lines | Component note, participant, appendix | Single, double, heavy, dotted, and titles in rules. The pinned Java SVG renderer throws on rules in standalone `@startcreole`; the executable records the exception. |
| Hyperlinks | Mixed, component, legacy, link probes | Plain addresses, explicit labels and tooltip syntax have Java evidence. Creole markers in a link display label stay literal. Object attachments and inline SVG links retain the HTTPS export policy. Authored targets survive image denial. Java supports triple-bracket class-member links. That rendering path, URL base rewriting and untested URL grammar remain partial. |
| Code | Component note, legacy, standalone | A physical-line `<code>` fence gives literal, monospace content. Inline tags are displayed literally and their contents can still contain active markup. Literal image markup dispatches no resource call. |
| Tables | Component note, table variants, title and class-member probes | Multiple columns, multiline cells, explicitly bold headers, mixed text, links and image cells, row/background/border colors. Left and right alignment, transparent borders and unbolded headers are exercised. The oracle also covers class-member tables and a state diagram title. Their rendering remains pending. |
| Trees | Component note, standalone, class-member and title probes | Indentation determines depth. Markers and nested style use shared measurement. The class compartment and state-title variants have Java evidence. |
| Special characters | Legacy, independent UTF-8 test | Direct Unicode, numeric decimal forms and `<U+…>` lower to visible text. The hex HTML entity form in the legacy fixture remains literal, as in the pinned Java run. Named font faces use the caller's registered fonts. |
| Legacy HTML-like forms | Legacy, component, background, permutations | Font, size, foreground, background, decoration colors, subscript and superscript. Ordered, reversed and spaced font attributes are covered. Same-tag nesting stops at the first closing tag. Crossed or invalid tags preserve literal text and later siblings. Authored backgrounds remain scoped to marked runs. Font family names resolve against explicit faces. |
| Image URL and scale | Component, raster resources, image attributes, artwork, offline HTTPS probe | Local and caller-supplied URL snapshots require their respective grants. PNG, JPEG, GIF, and self-contained SVG shapes contribute bounded dimensions. SVG snapshots have a 128 KiB input cap, dimensions up to 1024 px, and limits on XML depth, node count and geometry complexity. The supported shapes use solid paints and bounded transforms. Scripts, stylesheets, links, fonts, DTDs, image references, and general SVG features such as filters and gradients are rejected. Java displays a decode error for the tested `valign` and `vspace` permutations. diagrs supports these as an extension. The CLI and WASM resolver refuse URL resources. |
| OpenIconic | Legacy and catalog tests | Inline icons, tint, scale and catalog commands. An unrecognized name produces no visible icon. |
| Sprites | Component and C4 previews, raster resources, artwork, local file sprites | Simple, packed 4-/8-level, and compressed 4-/8-/16-level grayscale sprites, 4096-color palette rows, and inline SVG shapes. Sequence and component fixtures use unquoted relative PNG, JPEG and bounded SVG files with the local grant. File sprites use the same decoder as inline images, including GIF, and retain intrinsic color and declaration origins. Java also accepts WebP, absolute paths and ZIP entries. diagrs supports root-scoped relative files and leaves WebP, archive entries, bundled sprite-file names and general SVG outside this subset. URLs are unavailable for file sprite declarations in both renderers. |
| Delay and return labels | Sequence delays and colored returns | Rich captions and return labels retain authored ranges. Returns accept opaque CSS color names and three- or six-digit hexadecimal colors, retain simple bracketed call colors when no override is given, and preserve the linked label when the arrow color changes. In Teoz, an internal `& return` shares a row with the preceding message unless a positioned note or delay intervenes. Classic uses a separate row. PlantUML-specific color aliases such as `#business` and translucent colors remain unsupported. Concurrent groups other than Teoz message rows and unsupported external activation forms remain partial. |
| Appendices, lists and horizontal lines | [26 pinned Java observations](../../tests/rich-text/appendix-expected.json) | Activity, class, component/deployment/use case, Gantt, object, MindMap, nwdiag, note, sequence, state and WBS. Component, note and sequence also run through diagrs. Other contexts serve as upstream evidence for their own frontend changes. |
| Creole on Creole | Standalone document | `@startcreole` supports block and inline rich documents. Width and assets follow the same text service. |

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
