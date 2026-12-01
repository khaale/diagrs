## 1. Target and JS interface

- [x] 1.1 Probe analysis, layout, font/text, SVG and PNG dependencies on the browser target. Document the working capability set and package the assets required for component and sequence SVG rendering.
- [x] 1.2 Implement initialization, capabilities, analysis and selected-block rendering through the facade. Return typed JS values, diagnostics and source spans. Wire default-off grants and virtual resources.

## 2. Consumer validation

- [x] 2.1 Pack the versioned npm artifact with matching WASM, ESM, types, assets and licenses. Type-check a consumer and run it in a real browser from the installed tarball.
- [x] 2.2 Compare the same mixed, invalid and non-ASCII fixtures with native schema and expected facts. Display component and sequence SVG, check a denied include and a permitted virtual include, and verify isolation between callers. Confirm that diagram inputs cannot trigger implicit fetches. Decode PNG when advertised.
