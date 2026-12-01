## 1. Input and syntax

- [ ] 1.1 Establish the Rust library entry point and verify that an external caller can parse the baseline component fixture.
- [ ] 1.2 Implement include and procedure expansion with source mapping. Verify invocation, definition and included file spans on a generated component.
- [ ] 1.3 Expose typed AST nodes and recovery diagnostics. Verify that visibility and direction modifiers survive and unknown syntax yields a located diagnostic.

## 2. Structural queries

- [ ] 2.1 Resolve aliases, containment, ports and edge endpoints. Verify nested packages, implicit declarations and cross-boundary edges against fixture facts.
- [ ] 2.2 Demonstrate inventory validation against a sample catalog. Verify deduplication, source locations for unmatched entries and detection of a partial result without invoking layout.
