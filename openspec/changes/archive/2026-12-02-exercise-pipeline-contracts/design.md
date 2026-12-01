## Context

M1 establishes which PlantUML observations matter for compatibility. M1a establishes whether an independent Rust consumer can connect the documented modules. Its tiny test language exercises composition and carries no PlantUML coverage claim.

## Decisions

Create `crates/diagrs-core/` for source ranges, block results and typed family access, `crates/diagrs-graphics/` for the shared presentation and export types used here, and `crates/diagrs/` for registration and dispatch. Make graphics optional on the analysis path. The [module map](../../../../docs/module-architecture.md) assigns ownership as these contracts grow.

Place the consumer in `tests/pipeline-consumer/` as its own Cargo package. It depends on public library APIs. Keep the fixture frontend, family types, presenter, two deterministic layouts and in-memory output inside this consumer. Its rendering feature enables the graphics path. Production packages have no dependency on the consumer or knowledge of its family key.

Use a three-line fixture such as `node Café`, `node Store`, and `Café -> Store`. Parse the supplied source into a tiny typed AST with half-open UTF-8 byte ranges and lower it to two element identities and one directed relation. The presenter creates view occurrences and measures the labels. Each engine derives its placement from the measured input, for example by arranging boxes in a row or column. The presenter paints the returned placement. The exporter encodes the resulting scene coordinates into inspectable artifact bytes with a media type. Keep occurrence-to-model and model-to-source lookup available on the public results.

This slice needs only the interfaces and data exercised by those calls. M2 adds the real PlantUML frontend and structural model. M3 expands measurement, layout selection and scene contracts with styles, hierarchy, ports and production outputs. Keep the consumer running as those implementations arrive.
