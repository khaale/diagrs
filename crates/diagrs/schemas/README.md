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
