## Context

Sequence analysis can proceed alongside graph layout. Keep event semantics and source links accessible independently of painting.

## Decisions

**Lower sequence commands into a family model.** Preserve participant identities, external endpoints, branch membership, event order, parallel relationships and activation intervals.

This milestone owns sequence recognition and parsing at the normal PlantUML entry point. Reuse block scanning, preprocessing, source mapping and diagnostics from component analysis. Use a message-only block to exercise family dispatch and implicit participants. For Teoz inputs, interpret the parallel marker during analysis so a caller can replace the layout engine without losing that relationship.

**Provide a replaceable sequence layout implementation.** Measure participant columns and align events vertically according to order and parallelism. Place activation bars and fragment boundaries before building the common scene.

## Risks and trade-offs

Parallel messages and virtual endpoints exposed failures in the earlier audit. Check event facts against upstream examples as well as a manually annotated alt/else case.
