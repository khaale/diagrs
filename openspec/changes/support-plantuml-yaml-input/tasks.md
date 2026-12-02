## Implementation and acceptance

- [ ] 1. Confirm the pinned YAML subset and parser position and safety behavior. Add original positive and malformed fixtures.
- [ ] 2. Recognize YAML framing and lower ordered data with source-linked diagnostics.
- [ ] 3. Verify rendering and mixed SVG pipe framing, including preservation of valid sibling blocks after malformed YAML.
- [ ] 3.1 Implement the common JSON and YAML table presentation. Verify nested connectors, key and array order, decoded quotes and escapes, booleans, null versus the string `"null"`, exact large numbers and empty collections. Compare native SVG and PNG with the pinned oracle and run JSON inspection and Files rendering holdouts.
- [ ] 4. Publish paired examples, update the support matrix and run the batch regression gate where available.
