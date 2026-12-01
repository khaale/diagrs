## Why

A frontend needs to inspect and render diagrams locally with the same Rust semantics used by a native caller.

## What Changes

Build a browser WebAssembly module and ship it as an npm-compatible package with an ES module wrapper, TypeScript declarations and the resources required by its declared engines and formats.

## Capabilities

- `bindings/browser`

## Impact

Uses the portable inspection schema from provide-native-cli and the existing permission and rendering contracts. A native executable is unnecessary for execution in the browser.
