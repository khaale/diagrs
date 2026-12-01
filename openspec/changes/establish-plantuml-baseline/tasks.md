## 1. Oracle and fixtures

- [ ] 1.1 Select the baseline and document an invocation that reports the chosen version on a clean checkout.
- [ ] 1.2 Commit representative positive and negative inputs plus their include trees. Verify provenance and validate their JSON expectations against the fixture schema.

## 2. Comparison

- [ ] 2.1 Run the oracle on every baseline case and verify per-block outcomes, including the negative case.
- [ ] 2.2 Publish a reuse decision for both Rust candidates. Include findings for containment, hidden hints, expansion origins and the resolved dependency tree of an analysis-only consumer. Identify the frontend adapter or extraction needed to keep drawing dependencies optional.
- [ ] 2.3 From a clean checkout, run the hidden-edge comparison twice against the same accepted input and reviewed expectation. A matching observed result must pass. Remove only the ordering hint from a copy of that result and verify that the comparison identifies the block, edge and missing hint and exits unsuccessfully while Java acceptance still passes. Document the command.
