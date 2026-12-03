# Packed browser consumer acceptance

Build the tarball from the repository root using the
[browser package instructions](../../crates/bindings/wasm/README.md). Provide a
compatible Chrome or Chromium executable with `BROWSER_EXECUTABLE`, or install
the Chromium version pinned by this fixture through Playwright.

```sh
npx --yes playwright@1.65.1 install chromium
node tests/browser-consumer/run.mjs target/browser-dist/diagrs-wasm-0.1.0.tgz
```

The runner uses a clean temporary npm project, installs the tarball, compiles
the TypeScript consumer and serves the installed ESM and WASM over loopback
HTTP. Chromium checks default, explicit URL and explicit bytes initialization.
Set `BROWSER_CONSUMER_KEEP=1` to retain the temporary project for debugging.

The fixture compares AST and model results against the native facade and the packaged v1 schema. It also compares shared-language AST and model results against the native CLI for v1 and v2 and validates both packaged schemas. It checks ordered component and sequence facts,
multibyte authored ranges, recoverable document errors, per-call permissions
and limits, nested virtual includes, bundled C4, and zero implicit fetches. Async URL tests use separate loopback
origins to check nested includes and themes, preserved source ranges, bounded
responses and zero requests to denied destinations.
SVGs must display with shaped text and PNGs must decode in the browser. Files and JSON cases compare both inspection versions against the native CLI and render a valid sibling after a malformed JSON block.

The runner also opens the generated compatibility gallery from disk. It
derives the expected cards and print pages from the fixture metadata, checks
native SVG dimensions and same-scale ratios, exercises the text filter and
print control, then renders the complete print view in Chromium.
