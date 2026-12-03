# diagrs browser package

`diagrs-wasm` is an ES module for applications that analyze and render PlantUML
in the browser. It supports portable inspection v1 and v2 (AST and model),
plus SVG and PNG for the nine supported UML model types. Component, Class,
Object, Use Case, Deployment and State use the bundled `graphviz-rust` engine
by default, including nested graphs. Select ELK with an engine override or
`!pragma layout elk`. Sequence, Activity
and Timing use their own layout engines. Files uses an outline, and JSON and
YAML use structured-data tables. Both pipelines use the `outline` engine key.
Request model inspection v2 for typed Files, JSON and YAML payloads. The package embeds Golos Text in its WASM and
renders glyph outlines, so images require no external fonts. See
`capabilities()` and the [PlantUML support matrix](../../../docs/compatibility/plantuml.md)
for scope. [Graphviz profile and host coverage](../../../docs/compatibility/plantuml-classic-layout.md)

## Browser usage

Install the packed tarball with `npm install /path/to/diagrs-wasm-0.1.0.tgz`.
Import from `diagrs-wasm` using your bundler or an import map. Serve the ESM
and WASM assets over HTTP, using `application/wasm` for the WASM. The default
initializer loads the WASM beside the glue. Pass a URL, URL string, or bytes
to locate it yourself, for example when your bundler rewrites asset URLs. The
first successful initialization per loaded module selects the WASM asset.
Separate callers can share that instance because each call supplies its own
input policy and resources.

```ts
import { initialize } from "diagrs-wasm";

const app = await initialize();
const source = { id: "diagram.puml", text: '@startuml\ncomponent "Café API"\n@enduml' };
const inspection = app.inspect(source);
const block = inspection.blocks[0];
if (block) {
  const rendered = app.render(source, block.id);
  if (rendered.status === "rendered" && rendered.artifact.format === "svg") {
    const image = new Image();
    image.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(rendered.artifact.text);
    document.body.append(image);
  }
}
```

Pass `{ format: "png" }` as the fourth argument to `render` for a
`Uint8Array`. Use the 1-based block ID from inspection on the same source
and input options. The default layout follows the facade's engine selection.
An authored engine request can yield a located render error. Rendering returns
a tagged result with block completeness, block and document diagnostics, and
any layout warnings.
Initialization and invalid API arguments use JS errors.

For editor selection, use the exact UTF-8 snapshot identified by
`source_id`, which may be an included file. For example, if `range` is an
authored range covering the declaration above, convert byte offsets into
UTF-16 offsets for a JS string or textarea.

```ts
const bytes = new TextEncoder().encode(source.text);
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const utf16Offset = (byte: number) => decoder.decode(bytes.subarray(0, byte)).length;
textarea.setSelectionRange(utf16Offset(range.start), utf16Offset(range.end));
```

## Input resources and permissions

All grants default to false. Source IDs and virtual file keys are relative
slash-separated paths with no empty, `.` or `..` segments. The top-level
`<stdlib>` segment is reserved for bundled resources. Virtual includes
resolve relative to the including file. Parent segments in include requests may
only traverse within the virtual root. Provide text snapshots under `files`
and grant `permissions.localFiles` on each call that needs them.

```ts
const source = { id: "examples/main.puml", text: "@startuml\n!include defs.iuml\n@enduml" };
const input = {
  files: { "examples/defs.iuml": 'component "Café API"' },
  permissions: { localFiles: true },
};
const model = app.inspect(source, input);
```

Bundled C4 resources additionally require `permissions.bundledLibraries`.
Macro, expression, conditional and loop grants follow the ordinary PlantUML
frontend policy and supported syntax. Resource maps, grants and expansion
limits are scoped to one call. Pass PNG, JPEG, GIF, or supported self-contained SVG byte arrays under `images` and grant
`permissions.localFiles` to embed them. Inline hyperlinks are navigation data
and only permitted HTTPS targets become SVG anchors.

Use `inspectAsync` and `renderAsync` with `permissions.urls` and explicit
`urlOrigins` to load HTTP(S) text includes and themes. The synchronous methods
perform no URL requests. The browser transport uses credential-free Fetch and
requires CORS for cross-origin resources. It refuses redirects because Fetch
withholds the redirect destination for manual requests.

```ts
const config = {
  permissions: { urls: true },
  urlOrigins: ["https://diagrams.example"],
};
const source = {
  id: "main.puml",
  text: "@startuml\n!include https://diagrams.example/components.iuml\n@enduml",
};
const inspection = await app.inspectAsync(source, config);
const rendered = await app.renderAsync(source, inspection.blocks[0].id, config);
```

Each async call owns its snapshots. It fetches up to 64 distinct resources and
bounds reads by the remaining expansion budget, an 8 MiB snapshot cache,
and a five-second fetch deadline.
Relative child directives resolve from the canonical URL of the containing
snapshot. [URL acceptance](../../../docs/compatibility/plantuml-url-resources.md)

## Build and verification

From the repository root, use a Rust toolchain with the
`wasm32-unknown-unknown` target and rust-docs component, Node.js, npm and the
matching wasm-bindgen CLI.

```sh
rustup target add wasm32-unknown-unknown
rustup component add rust-docs
cargo install --locked wasm-bindgen-cli --version 0.2.130
node crates/bindings/wasm/tools/pack.mjs
node tests/browser-consumer/run.mjs target/browser-dist/diagrs-wasm-0.1.0.tgz
```

The pack command selects the npm version from Cargo metadata and includes the
ESM glue, WASM, declarations, portable JSON Schema and redistribution notices.
Set `WASM_BINDGEN` to an explicit CLI path if needed. The consumer command
installs the tarball in a temporary project, type-checks its consumer and runs
it in Chromium. Set `BROWSER_EXECUTABLE` to use an existing Chrome or
Chromium installation, or install Playwright's Chromium first as described in
the [consumer test README](../../../tests/browser-consumer/README.md).


Inspection defaults to v1. Use `app.inspect(source, options, "ast", 2)`
for per-block projection outcomes, typed shared PlantUML commands, and
authored declaration colors and stereotypes. The package exports `InspectionV2` and both JSON Schemas.
See the [portable inspection contract](../../diagrs/schemas/README.md) for
version behavior.
