## Context

Sequence analysis can proceed alongside graph layout. Keep event semantics and source links accessible independently of painting.

The PlantUML crate owns sequence recognition, its AST and lowering. Put the notation-independent model and queries in `crates/families/sequence/`. Its optional presenter prepares measured events and paints the placed result. The separate `crates/layouts/sequence/` engine consumes that measured input. Register the family and engine through the existing facade contracts. The analysis work depends on the component milestone's family registration. Presentation reuses the graphics and exporters delivered by the rendering milestone.

## Decisions

**Lower sequence commands into a family model.** Preserve participant identities, external endpoints, branch membership, event order, parallel relationships and activation intervals.

This milestone owns sequence recognition and parsing at the normal PlantUML entry point. Reuse block scanning, preprocessing, source mapping and diagnostics from component analysis. Use a message-only block to exercise family dispatch and implicit participants. For Teoz inputs, interpret the parallel marker during analysis so a caller can replace the layout engine without losing that relationship.

**Provide a replaceable sequence layout implementation.** The presenter measures headers and message labels. The engine computes participant columns from those measurements, aligns events vertically according to order and parallelism, and places activation bars and fragment boundaries. The presenter turns that geometry into the common scene.

## Risks and trade-offs

Parallel messages and virtual endpoints exposed failures in the earlier audit. Check event facts against upstream examples as well as a manually annotated alt/else case.
