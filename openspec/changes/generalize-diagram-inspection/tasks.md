## 1. Registration and portable format

- [ ] 1.1 Specify public syntax and semantic projector registration, type checks, schema identity and version behavior. Preserve v1 payloads and source references.
- [ ] 1.2 Move built-in inspection behind the same extension points. Route by notation for AST and by family for model. Report missing-model and missing-projector outcomes and preserve sibling results.

## 2. External consumer and host acceptance

- [ ] 2.1 From a separate analysis-only consumer, register two input syntaxes for one family and inspect equivalent facts, checking each input's own AST, diagnostics and origins.
- [ ] 2.2 Register the consumer's independent family with its own payload shape without changing the facade. Verify no render dependencies, test missing projector and recovery, and validate schema and host parity with the native CLI and browser for shipped families.
