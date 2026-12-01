# Portable inspection v1

The facade's `Application::inspect(notation, source, view)` returns a serializable
`Inspection` for `InspectionView::Ast` or `InspectionView::Model`. The
[JSON Schema](inspection-v1.schema.json) is also exposed as
`diagrs::inspection::SCHEMA`. Model inspection avoids retaining the expanded
syntax. Both views work without the facade's rendering features.

Use the same notation, source IDs, permitted resources and options when
comparing hosts. A source ID is the string form of the path in the host-supplied
`SourceFile`. Pass UTF-8 paths or virtual identifiers for portable identity.
The document's `source_id` identifies the entry resource. Each source range
identifies its own resource and uses half-open UTF-8 byte offsets, including
when the resource comes from an include. Origins carry the authored command,
the preferred location (outermost invocation when applicable), and ordered
include and invocation chains.

Blocks are ordered as authored and have one-based IDs scoped to the inspected
document. Within one block, each semantic inventory uses its own zero-based ID
space. Structural `parent`, `from` and `to` refer to element IDs. Sequence
participant endpoints refer to participant IDs. Each branch lists its direct
event IDs in authored order. Alternatives reference their branches in order,
with nested events reachable through those branches. IDs describe a particular
analysis snapshot.

An AST contains PlantUML commands after input expansion, including recovery
nodes. The corresponding source range might describe a definition or an
invocation rather than a literal copy of the expanded text. A model contains
family-specific catalog facts. A block can carry usable data with
`completeness: "partial"`. Missing family or unavailable data is represented by
`null`. Top-level diagnostics describe the document as a whole. A fatal document
error can yield an empty block list. An unregistered notation is a facade
configuration error returned separately from the inspection payload.

The shared [mixed](../../../tests/portable-inspection/mixed.puml) and
[partial](../../../tests/portable-inspection/partial.puml) fixtures exercise the
native and browser contracts with multibyte labels, resource policy and
structural and sequence identities.

## Portable inspection v2

Select v2 using `Application::inspect_versioned(notation, source, view,
InspectionVersion::V2)`, the native CLI flag `inspect --schema-version 2`,
or the fourth argument to browser `inspect`. The [standalone schema](inspection-v2.schema.json)
is exposed as `diagrs::inspection::SCHEMA_V2`. Version 1 remains the default
and keeps its closed set of payloads. Version 1 represents extensions as
`data: null`.

Each v2 block has a `projection` outcome. `available` carries a `schema_id`
and a payload in `data`. `missing_model`, `missing_syntax` and
`missing_projector` identify unavailable inputs or capabilities. An
`invalid_payload` reports the schema ID and validation error. Every
unavailable projection leaves `data` null and retains the block's family
when known, completeness, authored source range and diagnostics. Projection
outcomes do not alter the underlying analysis. Rust callers can separately
query typed models through `analyze_recovering`.

Built-in payloads use the `urn:diagrs:` namespace and their documented
shape under `data`. A linked extension supplies its own Draft 2020-12
schema via `PayloadSchema::extension`. Its absolute, version-specific
`$id` identifies the schema that validates `data.payload` in the
`{"kind":"extension","payload":...}` wrapper. Schemas can reference their
own definitions. The validator does not resolve external documents.
Use a new schema ID for an incompatible payload change. The schema ID
identifies a contract and does not request that the host fetch it.

A family can install a default typed `Projection<F::Model>` through
`Family::model_projector`. An application can also register or replace
that projector with `register_model_projector::<F>`. Re-registering the
family alone preserves its existing projector. Two Rust family types cannot
register under the same family key. A frontend supplies a typed syntax
projector through `Frontend::syntax_projector` and retains its AST on
blocks when syntax is requested. Replacing the frontend for a notation
replaces its syntax projector at the same time. Both paths use the same
portable location and origin types. See the [external consumer acceptance tests](../../../tests/pipeline-consumer/tests/portable_inspection.rs).
