## Context

Sequence analysis can proceed alongside graph layout. Keep event semantics and source links accessible independently of painting.

## Decisions

**Lower sequence commands into a family model.** Preserve participant identities, external endpoints, branch membership, event order, parallel relationships and activation intervals.

**Provide a replaceable sequence layout implementation.** Measure participant columns and align events vertically according to order and parallelism. Place activation bars and fragment boundaries before building the common scene.

## Risks and trade-offs

Parallel messages and virtual endpoints exposed failures in the earlier audit. Check event facts against upstream examples as well as a manually annotated alt/else case.
