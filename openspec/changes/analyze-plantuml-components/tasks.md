## 1. Input and syntax

- [ ] 1.1 Add the structural family and PlantUML frontend to the M1a workspace and wire them through the facade. From a consumer crate build and query the baseline fixture through the facade and inspect the concrete AST directly. Verify the analysis-only dependency tree excludes graphics, layout engines and exporters.
- [ ] 1.2 Expose authored source, expanded text and the origin map independently. Supply a relative include through an application resolver. Exercise a procedure producing two commands after a multibyte character and verify byte slices, invocation, definition and include chain through the public API.
- [ ] 1.3 Expose typed AST nodes and verify visibility and direction modifiers. Compare strict and recovering analysis on a known syntax error, a valid unsupported construct and an unrecognized line. Check diagnostic locations and completeness without invoking Java in the library.

## 2. Structural queries

- [ ] 2.1 Resolve aliases, containment, ports and edge endpoints. Verify nested packages, implicit declarations and cross-boundary edges against fixture facts.
- [ ] 2.2 Demonstrate inventory validation against a sample catalog. Verify filtering by a qualified role, deduplication, source locations for missing or ambiguous matches and detection of a partial result without invoking layout. Keep the matching policy in the consumer.
- [ ] 2.3 Register the M1a consumer's frontend and family alongside PlantUML. Verify family-specific queries and source origins under that configuration, then exercise a missing family registration and verify per-block diagnostics. Use the same public contracts available to third-party crates.
