## 1. Frontend

- [ ] 1.1 Write pairs for a message with implicit participants and for alt/else with explicit declarations. Assert exactly two participants and one directed message in the first pair, per-branch facts in the second, and each notation's own source spans. Compare resolved participants by their semantic facts across files.
- [ ] 1.2 Implement Mermaid parsing and lowering for the paired cases. Verify source navigation and that an unsupported event yields an incomplete result.

## 2. Consumer verification

- [ ] 2.1 Run the same branch and catalog queries on both models and compare semantic results.
- [ ] 2.2 Use the same sequence engine and SVG exporter for both views. Verify participant identities and message placement through both paths.
