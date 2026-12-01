# Portable inspection

The facade's `Application::inspect(notation, source, view)` returns a serializable
`Inspection` for `InspectionView::Ast` or `InspectionView::Model` using
[v1](inspection-v1.schema.json), exposed as `diagrs::inspection::SCHEMA`.
Use `Application::inspect_versioned` with `InspectionVersion::V2` to select
[v2](inspection-v2.schema.json), exposed as `diagrs::inspection::SCHEMA_V2`.
Model inspection avoids retaining the expanded syntax. Both versions work
without the facade's rendering features.

V2 adds typed PlantUML `shared` AST nodes for annotations, sprites and text
bodies, skin parameters, visibility, orientation, groups, and links.
Structural and sequence declarations expose the authored `color` token
(`null` when absent). Sequence declarations also expose `stereotypes`.
The model projection has the same fields in both versions.

The CLI and browser continue to default to v1. Its closed schema stays
compatible with existing validators. A shared node in a v1 AST appears as a
`recovery` node with its expanded text, source origin and a projection
diagnostic. This diagnostic is local to the node. The block's completeness and
diagnostics still describe analysis. Consumers can discover the two supported
versions through `inspection_schema_versions` and select v2 explicitly.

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

The [shared fixture](../../../tests/portable-inspection/shared.puml) exercises
both versions against the native CLI and packed browser API.
