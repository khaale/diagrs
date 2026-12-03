## Implementation and acceptance

- [x] 1. Confirm the pinned YAML subset and parser position and safety behavior. Add original positive and malformed fixtures.
- [x] 2. Recognize YAML framing and lower ordered data with source-linked diagnostics.
- [x] 3. Verify rendering and mixed SVG pipe framing, including preservation of valid sibling blocks after malformed YAML.
- [x] 3.1 Implement the common JSON and YAML table presentation. Verify nested connectors, key and array order, decoded quotes and escapes, booleans, null versus the string `"null"`, exact large numbers and empty collections. Compare native SVG and PNG with the pinned oracle and run JSON inspection and Files rendering holdouts.
- [x] 4. Publish paired examples, update the support matrix and run the batch regression gate where available.

## Residual PlantUML YAML compatibility

- [x] 5. Confirm the three compatibility forms with pinned PlantUML 1.2026.2 and add original synthetic fixtures.
- [x] 6. Accept the legacy YAML close, bare percent scalars and bracket-prefixed block keys and list items with exact UTF-8 spans. Verify standard YAML, malformed recovery, quoted and block scalars, and JSON and Files holdouts.
- [x] 7. Compare original synthetic SVG and PNG results, update the support matrix, and verify all four private failures and retained successes in the existing and C4-capable replay profiles. Verify ordered batch parity, strict OpenSpec validation and independent acceptance and review before the scoped commit.
