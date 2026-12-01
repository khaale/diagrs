## Semantic domains

Expose class and interface classifiers, owned members, inheritance and associations. Expose objects with their identity, field values and links. Preserve actors, use cases, system boundaries and directed include/extend relations. Deployment nodes and artifacts have typed identities and containment; connections resolve across boundaries. Reuse existing element IDs, relations, origins and query traversal where their invariants fit. Define the direction and optionality of the new facts with worked examples.

## Independent verification

Build reference models through public Rust constructors or a small consumer-defined notation. Validate their portable projection using the shared inspection extension. Use stable aliases and semantic relation keys for cross-input comparisons. Local IDs are meaningful within their block. The PlantUML lowering change checks dialect behavior against the same expectations with its own source ranges.

## Public Rust contracts

The structural crate exposes `uml::{class, object, use_case, deployment}`.
Each module provides a model and a family type. Frontends use the family
type with `Block::new`, and applications register it with
`Application::register_family`. Consumers retrieve the typed model with
`Block::model`. Each model's `graph()` exposes inventories, lookups by
typed ID, and traversal from a child to its immediate and outer ancestors.
Class and object models also expose member and field queries by owner.

IDs are local to the model that issued them. The frontend resolves names
and aliases to those IDs. An alias is optional and separate from the
readable name. A relation connects two existing elements and can carry an
optional label. Construction requires an origin for every fact. An invalid
owner, parent or endpoint causes the constructor to return `None` or
`false` before insertion. The frontend can attach a diagnostic to the
recovered block. Containment uses existing parents, so it stays acyclic.

| Domain | Example and interpretation |
|---|---|
| Class | `SAVINGS → ACCOUNT` with kind inheritance means Savings specializes Account. Both endpoints are classes or both are interfaces. `ACCOUNT → AUDIT` with kind realization implements an interface. An association may be undirected or directed toward its navigable end. `currency` is an attribute owned by Account. An operation is a separate member kind. Attribute types and operation return types are optional names. |
| Object | `CART` owns fields `total = 19.50` and `coupon =`. The value text preserves the explicit empty value and the spelling of the numeric value. Each object has its own identity and a link resolves two object IDs. |
| Use Case | A use case can have a system boundary as its parent. Actors and boundaries are roots. An actor can have an undirected association with a use case. `PAY → VERIFY` with kind include means Pay includes Verify. `RECEIPT → PAY` with kind extend means Receipt extends Pay. |
| Deployment | Cloud contains Worker, which contains App. Store contains DB. App can connect to DB across those boundaries. Nodes can own nodes or artifacts. A directed connection records direction from the source to the target. |

Undirected relations preserve the supplied endpoint order for inspection.
The model preserves the ordered inventories and source links of all four
domains. It models these structural facts at block scope. Classifier
names in member types are textual and object identities are independent
of a classifier in any other block.

## Portable payload

The family registrations supply projectors through the M7i v2 extension
contract. The [payload schema](../../../../crates/families/structural/src/uml/structural-uml-v1.schema.json)
uses the ID `urn:diagrs-structural:uml:1`. Its top-level `kind`
identifies the domain. The payload carries model-local IDs for looking up
parents, owners and endpoints, plus authored ranges, include chains and
invocations. Completeness and located diagnostics are part of the v2
block envelope. The existing component registration continues to use its
established payload and typed model.

The [reference fixtures](../../../../tests/pipeline-consumer/fixtures/m7m/README.md)
document semantic comparisons and source checks for dialect consumers.
