## 1. Commands and data

- [ ] 1.1 Specify argv, the block selection convention, stdout/stderr and status codes. Add the versioned schema and shared projections for AST, diagnostics and family facts.
- [ ] 1.2 Implement check, inspect, capabilities and render through the facade. Support files, stdin, scoped permissions, layout selection and SVG/PNG export.

## 2. Distribution and acceptance

- [ ] 2.1 Run an external caller on a multi-block component/sequence fixture and invalid input. Check source spans, block order, partial results and JSON schema. Decode exported images and check the requested block. Exercise a denied include and a per-call layout override.
- [ ] 2.2 Verify Cargo installation and execution from a packed release archive. Document supported targets, install/uninstall and coexistence with a shim. Verify the analysis-only Rust consumer.
