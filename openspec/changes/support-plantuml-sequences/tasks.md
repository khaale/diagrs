## 1. Analysis

- [ ] 1.1 Implement sequence AST lowering. Verify that branch queries return the correct messages in source order and resolve to the original spans.
- [ ] 1.2 Handle external endpoints, activation changes and parallel events. Verify each against reviewed sequence fixtures without creating a fictitious participant.

## 2. Layout and export

- [ ] 2.1 Implement sequence geometry against the family layout contract. Verify that parallel events share a row and fragment bounds enclose the appropriate events.
- [ ] 2.2 Render through the shared scene to SVG and PNG. Verify activation geometry and text placement.
- [ ] 2.3 Lay out the same view with a caller-provided sequence engine and a spacing override. Verify changed spacing, preserved view identities and isolation on the next call.
