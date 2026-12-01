## 1. Dialect cases

- [ ] 1.1 Add unchanged multi-block, C4 standard-library, styling and invalid fixtures. Verify the pinned Java outcome and reviewed per-block facts.
- [ ] 1.2 Select representative project documents with known provenance and verify they run unchanged from a clean checkout.
- [ ] 1.3 Run the unchanged C4 person/container/relation case against the preceding implementation via the analysis-only structural query API used for ordinary components. Record the revision and actual versus expected roles, endpoints, label and authored source spans. If it already passes, select and document a different observed failure on a Java-valid unchanged input.
- [ ] 1.4 Implement the missing include, expansion or structural behavior shown by the fixtures. Exercise the C4 case and the local same-name procedure scenario through the public analysis API with their required resource and evaluation permissions. Verify a located denial with expansion disabled. Verify that at least one previously failing Java-valid case now passes the same reviewed assertions on the same input. Link before/after evidence in the report.

## 2. Coverage reporting

- [ ] 2.1 Produce a versioned coverage report and verify that each claim links to passing acceptance and semantic cases.
- [ ] 2.2 Run a negative control that loses a valid construct. Verify that the report exposes the gap and excludes that construct from the compatibility claim.
