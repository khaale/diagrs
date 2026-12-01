## 1. Analysis

- [ ] 1.1 Recognize sequence blocks from unchanged PlantUML text, parse typed commands and lower the AST. Test a message-only block with two implicit participants and an alt/else example with per-branch order and source spans.
- [ ] 1.2 Handle external endpoints, activation changes and parallel events. Verify each against reviewed sequence fixtures without creating a fictitious participant.

## 2. Layout and export

- [ ] 2.1 Implement sequence geometry against the family layout contract. Verify that parallel events share a row and fragment bounds enclose the appropriate events.
- [ ] 2.2 Render through the shared scene to SVG and PNG. Verify activation geometry and text placement.
- [ ] 2.3 Start from an unchanged Teoz fixture with an ampersand-prefixed message. Verify the parallel group's identities at both engines, same-row placement by the built-in engine, and a caller engine's spacing override isolated to one call.
