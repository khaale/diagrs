## 1. Analysis

- [x] 1.1 Recognize sequence blocks from unchanged PlantUML text, parse typed commands and lower the AST. Test a message-only block with two implicit participants and an alt/else example with per-branch order and source spans.
- [x] 1.2 Handle external endpoints, activation changes and parallel events. Verify each against reviewed sequence fixtures without creating a fictitious participant.
- [x] 1.3 Register the sequence family through the existing facade. Build a consumer with sequence presentation disabled and query both structural and sequence blocks from one PlantUML source. Verify distinct block-scoped identities and an analysis dependency tree free of graphics and concrete engines.

## 2. Layout and export

- [x] 2.1 Implement sequence geometry against the family layout contract. Verify that parallel events share a row and fragment bounds enclose the appropriate events.
- [x] 2.2 Implement the sequence presenter behind the family's presentation feature and keep the built-in engine in the separate layout package. Verify activation geometry and text placement through the existing scene, SVG and PNG adapters, and inspect package dependencies against the module map.
- [x] 2.3 Start from an unchanged Teoz fixture with an ampersand-prefixed message. Verify the parallel group's identities at both engines, same-row placement by the built-in engine, and a caller engine's spacing override isolated to one call.
