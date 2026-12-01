# PlantUML Creole compatibility

**Partial.** The executable inventory compares the supported component and
sequence frontends and standalone Creole with Java PlantUML 1.2026.2
(bb8550d). It records Java observations for the other appendix families.
The [unified HTML and print gallery](examples/index.html) shows Java SVG alongside
diagrs SVG and native PNG. The structural cases include Java ELK previews. The
standalone source uses Java’s Creole text layout. The [Creole guide](https://plantuml.com/creole)
defines the inventory.

| Guide section or variation | Evidence | Verified scope and boundaries |
| --- | --- | --- |
| Emphasis and style equivalence | Mixed, legacy, background | Bold, italic, nested bold/italic, monospace, strike, underline and wave. Legacy tags produce the corresponding measured runs. Creole and HTML markup remain inspectable through authored ranges. |
| Lists | Component note and legend, standalone, participant, appendix | Bullets and numbers through three levels, including ordered depth and numbering. The mixed bullet and numbered case is covered by the appendix fixture. Nested markers inside class/object members can behave differently in Java. |
| Tilde escapes | Legacy | A tilde before a recognized delimiter protects the token. Crossed styles retain the unmatched inner opening marker. Unclosed midline bold stays literal. More delimiter combinations than the reviewed cases may differ. |
| Headings | Standalone, multiline participant, component note | Levels one through four, independent label styles and measured heights. |
| Emoji | Legacy, catalog tests | Named and numeric icon lookup, original color, recoloring, monochrome and scaling forms. The offline catalog is derived from the exact JAR. The Unicode 26, 27, 1F3, 1F4, 1F5, 1F6 and 1F9 listing commands have native analysis checks, with rendered oracle evidence for block 26. Unknown emoji uses a placeholder. |
| Horizontal lines | Component note, participant, appendix | Single, double, heavy, dotted, and titles in rules. The pinned Java SVG renderer throws on rules in standalone `@startcreole`; the executable records the exception. |
| Hyperlinks | Mixed, component, legacy | URLs, display label and optional quoted URL / tooltip parts are represented separately. Creole markers in a Java link display label are literal. Existing object attachment links and the HTTPS SVG policy are retained. The PNG has the same visual marks. Authored targets survive denial of image permissions. Top-level URL base rewriting and every Java URL grammar permutation remain outside the verified set. |
| Code | Component note, legacy, standalone | A physical-line `<code>` fence gives literal, monospace content. Inline tags are displayed literally and their contents can still contain active markup. Literal image markup dispatches no resource call. |
| Tables | Component note, table variants | Multiple columns, multiline cell, explicitly bold headers, mixed text, links and image cells, row/background/border colors. Left and right cell alignment, transparent borders and unbolded headers are exercised. Class-member table alignment is pending its own frontend. |
| Trees | Component note, standalone | Indentation determines depth. Markers and nested style use the shared text measurement path. |
| Special characters | Legacy, independent UTF-8 test | Direct Unicode, numeric decimal forms and `<U+…>` lower to visible text. The hex HTML entity form in the legacy fixture remains literal, as in the pinned Java run. Named font faces use the caller's registered fonts. |
| Legacy HTML-like forms | Legacy, component, background | Font, size, foreground, background, decoration colors, subscript and superscript. The PNG checks compare marked and unmarked pixels over a colored component, yellow note and sequence frame. Font family names are resolved against explicit faces. |
| Image URL and scale | Component, image grant test, browser consumer | Authorized local and caller-supplied URL PNG snapshots, scaled dimensions, byte and decode limits, a 128 MiB PNG output raster limit, and located denials before any resolver call. The native CLI and browser resolver do not fetch URLs. External formats such as JPEG/GIF, SVG resources, and legacy image alignment options are outside verified coverage. |
| OpenIconic | Legacy and catalog tests | Inline icons, tint, scale and catalog commands. An unrecognized name produces no visible icon. |
| Sprites | Component and existing C4 previews | Simple uncompressed grayscale sprites and scaled/tinted rich fragments. Existing C4 and embedded sprite placement uses the established compact geometry. Compressed sprite declarations remain unsupported. |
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

## Reproduce

Use the repository's [pinned Java setup](../../tests/plantuml-baseline/README.md).
Build the native CLI and run the paired checks.

```sh
cargo build --locked -p diagrs-cli
python3 tests/rich-text/check.py --jar /path/to/plantuml.jar \
  --diagrs target/debug/diagrs --output /tmp/diagrs-creole-gallery
cargo test --locked -p pipeline-consumer --no-default-features --test rich_text
cargo test --locked -p pipeline-consumer --features render,sequence-render --test rich_text
```

The [consumer](../../tests/pipeline-consumer/tests/rich_text.rs) tests
equivalent PlantUML and independently parsed Markdown labels. It checks
different UTF-8 source spans, expansion provenance, typed model identity,
before-layout measurement, and width negotiation with a replacement engine.
The [browser consumer](../../tests/browser-consumer/README.md) compares
SVG run positions and line breaks with the native executable and decodes PNG
using the browser's image decoder.

## Starting observation

The unchanged [mixed message](../../tests/rich-text/mixed.puml) at diagrs
`79d6c1d` stripped bold and wave markers, retained the nested italic and strike
markers in visible text, printed the legacy size and color tags, and emitted
no anchor for the message link. Java rendered nested bold/italic, strike, wave,
a red 24 px run, a linked literal label and a hard break.
