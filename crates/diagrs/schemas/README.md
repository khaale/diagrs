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
Sequence `delay` and `return` nodes expose their authored labels in v2.
An authored return may also carry a `color` and a `parallel` marker. Colored
message nodes expose the authored `color` in v2. V1 retains delay and
return command text and origin through recovery nodes. Delays
are presentation rows. Lowered returns are messages in both model versions.
The component model projection has the same fields in both versions.
V2 also adds PlantUML Activity, State and Timing commands and
their corresponding family model projections. In v1, behavioral AST
commands use recovery nodes and their text and origin remain available.
Behavioral model data is null in v1. The block still reports its family,
completeness and analysis diagnostics.

V2 adds `structural_uml` AST commands for Class, Object, Use Case and
Deployment blocks. The Object, Use Case and Deployment payloads use the
[structural UML extension schema](../../families/structural/src/uml/structural-uml-v1.schema.json)
with ID `urn:diagrs-structural:uml:1`. Class uses the
[Class extension schema](../../families/structural/src/uml/class-v2.schema.json)
with ID `urn:diagrs-structural:class:2` for the package facts. V1 uses the existing `other_structural`
diagram kind and recovery nodes for the new syntax. Model data is null, with
family identity, analysis diagnostics and completeness still available.

Class payloads with declared packages include `packages` and `membership`.
Each package has an ID, optional parent package ID and authored origin.
A package reopened in the same scope lists the later declaration origins in
`reopened`.
Membership records pair a classifier ID with its immediate package ID.
Classifier, member and relationship IDs keep their original domains.
Class payloads also include `abstract_class` and `enum` classifier kinds and
`enum_literal` members. Members with authored visibility expose
`visibility`. Operations with parameters expose an ordered `parameters`
array with `name`, `type_name` and `origin` for each parameter. An operation's
`type_name` gives its optional result type. Parameters in an unchanged expanded
command point to their authored text. Transformed commands retain the full
authored command range and its include and invocation chain.

Class and Entity section boundaries use `separator` members. For an explicit
section rule, `name` contains the caption and `section_rule` selects the stroke.
Free-form Class rows use `text_row` with the authored display text in `name`.
Inline declaration clauses expose their referenced names and source ranges in
the AST `inheritance` list and lower to ordinary typed relations. The mixed
Class and Component subset uses the Class model with a `component` element kind.

Object packages appear as `package` elements. The `parent` ID of a package
or instance identifies its immediate containing package. Object fields
with alternate authored displays expose `text` alongside `name` and `value`.
Object composition points from the whole to the part. Optional
`from_end.multiplicity` and `to_end.multiplicity` retain the quoted end labels.

Standalone PlantUML Files and JSON bodies lower directly to typed models.
Model inspection v2 projects them as `urn:diagrs:files:1` and
`urn:diagrs:structured-data:1`. A Files entry has a model-local ID,
an optional parent ID, a kind, a name and a segment origin. Structured data
uses a root ID and a postorder inventory of typed values. Objects contain
ordered members with their own key origins and value IDs. Arrays contain
value IDs in index order. Number values are strings with the original JSON
lexeme. V1 leaves model data null for both families. Both AST views retain
the block envelopes and diagnostics.

BPMN syntax and the process family use the v2 extension envelope. The
[BPMN XML AST schema](../../notations/bpmn/src/bpmn-xml-v1.schema.json)
uses expanded names, element indices and byte ranges for elements, attribute
values and authored incoming and outgoing flow references. The
[process model schema](../../families/process/src/process-v1.schema.json)
uses authored string IDs for processes, nodes, flows and their references.
The semantic payload is independent of DI. Rust callers can separately
query source-linked authored planes on the analyzed block.

The CLI and browser continue to default to v1. Both published schemas now
accept the `opt` AST tag and the `optional` sequence event tag. Validate
payloads containing these tags with the updated schema for the selected
version. Earlier schema revisions reject the new tags.

PlantUML sequence numbering, combined fragments, arrow details and lifetime
actions extend the accepted objects in both schemas. Ordinary numbering
starts still use the existing integer `start` field. Hierarchical starts use
the same field with a string, and stop, resume and component increments use
`action`. Decorated messages optionally expose `arrow_details` alongside the
existing endpoints, head, line and label fields. Use the updated schemas for
payloads containing new values or properties.

Both schema revisions accept the `divider` tag in PlantUML AST commands
and sequence model events. The label retains the text between the two
equals signs on each side. The v2 sequence model optionally exposes
`participant_order`, a display-order permutation of stable participant IDs,
and `participant_boxes`. Each box has a model-local ID, a label, an optional
parent ID, direct member IDs, an opening origin and an optional closing origin.

A shared node in a v1 AST appears as a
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
event IDs in authored order. Alternative and optional fragments reference
their branches in order, with nested events reachable through those branches.
IDs describe a particular analysis snapshot.

Activity flows point to node indices and carry both their authored origin
and an optional branch-label origin. State parents and scoped endpoints
point to state indices. States with description rows expose an ordered
`descriptions` array with `text` and `origin` per row. Directional transitions
expose an optional `direction` alongside the existing endpoint and label facts.
Timing lifeline notation is available in the typed Rust model and the AST.
Timing events point to lifeline indices and carry
both the authored command origin and the timestamp origin. Portable times
are integer ticks in the exact JSON number range shared with JavaScript.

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

## Registering projection extensions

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
