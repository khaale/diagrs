## 1. Input and syntax

- [ ] 1.1 Establish the Rust library entry point and verify that an external caller can parse the baseline component fixture.
- [ ] 1.2 Expose authored source, expanded text and the origin map independently. Exercise a local procedure producing two commands after a multibyte character and verify byte slices, invocation, definition and include chain through the public API.
- [ ] 1.3 Expose typed AST nodes and verify visibility and direction modifiers. Compare strict and recovering analysis on a known syntax error, a valid unsupported construct and an unrecognized line. Check diagnostic locations and completeness without invoking Java in the library.

## 2. Structural queries

- [ ] 2.1 Resolve aliases, containment, ports and edge endpoints. Verify nested packages, implicit declarations and cross-boundary edges against fixture facts.
- [ ] 2.2 Demonstrate inventory validation against a sample catalog. Verify deduplication, source locations for unmatched entries and detection of a partial result without invoking layout.
