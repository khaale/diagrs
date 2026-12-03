# PlantUML residual Class and Object syntax

The comparison target is Java PlantUML **1.2026.2** (build `bb8550d`). The
independently authored source includes accepted blocks and Java rejections.
The fixture records the syntax verdict and the model or SVG facts reviewed
for each accepted block. The comparison uses the location of visible text and
markers. Layout and typography follow each renderer.
[Original fixture](../../tests/plantuml-baseline/cases/class-object-residual/input.puml) ·
[Expected facts and verdicts](../../tests/plantuml-baseline/cases/class-object-residual/expected.json)

| Accepted input | Analysis and rendering |
|---|---|
| `abstract Name`, Class and Entity bodies opening with `#color{`, and capitalized `Package`, `Entity` and `Class` declarations | The abstract classifier and package ancestry remain typed. An attached brace starts the body and the color fills the classifier. |
| Entity bodies with required fields, visibility-marked fields, typed operations and free-form rows | Typed fields and operations carry their own origins. Prose, inline italic text, untyped signatures, asterisk runs and names followed by an empty colon are display rows. The renderer keeps their authored order alongside typed members. Java can move operation-like rows into a separate compartment. |
| `hide empty members` in Class input | Populated member bands remain visible. Empty bands are omitted, as in the default Class presentation. |
| A colored `database` enclosure around classifiers | The database establishes a package scope. Syntax inspection identifies the database declaration and the shared presenter draws the colored cylinder. |
| A Class named `group` on a compact `-L{` crow's-foot arrow | The relation uses the two classifiers, the leftward direction hint and a many marker on the authored right endpoint. |
| Directional Class arrows and solid associations inside packages that introduce classifiers | An unqualified missing endpoint is introduced in the relation's package or at document level. A later declaration in the same scope supplies the same identity. Cross-scope unqualified lookup sees earlier declarations. A package endpoint still produces a diagnostic. |
| Object `o--` / `--o` and verified diamond-plus-arrow forms with quoted end labels | Aggregations have a hollow diamond. Compositions have a filled diamond. A navigable part also carries an arrow. Reversing the arrow form keeps the labels with their authored instances. |
| Object `Owner::field` on either or both endpoints, including `Package.Owner::field` | Dotted paths disambiguate package-scoped owners. A member qualifier must touch its unquoted owner name or alias. A space before `::` at the right endpoint keeps the colon-prefixed link label. Inspection records the member qualifier and any quoted label on each semantic end. Both renderers attach to the side of the visible member row. A qualifier for an absent field remains inspectable and uses the owner boundary. |
| Entity-to-Entity `-|>` | Both endpoints retain the Entity classifier kind. The specific Entity points to the general Entity with a hollow triangle. |
| Marked Object endpoints with quoted multiplicities | The labels retain their semantic ends and use measured clearance around the card, diamond and sampled shaft. A lateral labelled diamond between sibling cards can share a DOT rank. |

Java rejects a nonempty classifier body on one line, a missing or quoted
Object member qualifier in the verified link forms, and the probed mixes of
Class with Queue or Rectangle without `allowmixing`. A malformed link retains its
authored diagnostic range. The following Object block remains inspectable and
renderable.

The v2 syntax projection exposes Object qualifiers as `left_member` and
`right_member` in authored order. The Object model projection exposes them as
`from_end.member` and `to_end.member` in semantic order. Aggregation and
navigable composition and aggregation are distinct relation kinds. Existing
endpoint multiplicities remain on the same semantic ends.

## Verification

Run the pinned syntax harness with `oracle class-object-residual`. The two
consumer suites check typed facts, portable schemas, authored UTF-8 ranges,
visible row order and source-linked edge labels and marker positions.
[Oracle harness](../../tests/plantuml-baseline/README.md) ·
[Analysis and inspection](../../tests/pipeline-consumer/tests/plantuml_structural_uml.rs) ·
[Rendered scene](../../tests/pipeline-consumer/tests/uml_render.rs)

The default-grant replay rendered **257 of 305** diagrams, up from
**239 of 305** at `73e1f15`. All 239 retained SVGs were byte-identical.
All 257 successes matched singleton SVG bytes across nine ordered
batches. Of the 22 targeted inputs, 13 Class and all five Object inputs
now render. Four Class inputs reach remaining first blockers. Two use
`@endyml` inside a UML frame. Two mix classifiers with Queue or Rectangle
constructs. Separate synthetic probes confirmed Java accepts those shapes
with `allowmixing`. That broader mixed syntax remains outside this subset.
Ten Class and one Object inputs remain first blocked by the default-off
macro permission.

### Member rows, Entity inheritance and multiplicity clearance

The [independent attachment fixture](../../tests/plantuml-baseline/cases/class-object-attachments/input.puml)
covers left-facing and dashed Object links, a reversed link with a UTF-8 field
name, a missing field, an unqualified link, a malformed qualifier followed by a
valid block, Entity inheritance, and filled and hollow diamonds with
multiplicities. Run the syntax oracle with `oracle class-object-attachments`.
The mixed Entity/Class, Entity realization and Enum inheritance controls
verify the existing diagrs endpoint restrictions.

Pinned Java references show [row attachments](../../tests/plantuml-baseline/cases/class-object-attachments/object-member-links.java.svg),
[a hollow inheritance triangle](../../tests/plantuml-baseline/cases/class-object-attachments/entity-inheritance.java.svg),
and [endpoint labels](../../tests/plantuml-baseline/cases/class-object-attachments/cardinality-clearance.java.svg).
The pipeline consumer tests verify source-linked row centers, arrow and
dash paint, and at least three logical pixels of measured label clearance from
the marker, card and sampled shaft on both DOT engines and explicit ELK.
Conventional DOT can make a labelled lateral diamond link between sibling
cards occupy a short lane on the same rank. ELK continues to use its layered
ranking and orthogonal routes. Coordinates and typography are engine-specific.

| Replay profile | Before | After | Lost successes | Ordered stream and exit status |
|---|---:|---:|---:|---|
| Default grants | 286/305 | 287/305 | 0 | Match |
| Portal | 301/305 | 302/305 | 0 | Match |
| C4 | 302/305 | 303/305 | 0 | Match |

The new success is an unchanged Entity input with four direct relations,
including one inheritance. Five retained Object diagrams change SVG geometry
while preserving their portable models. Four gain multiplicity clearance
and one gains member row anchors. Each profile was checked as singletons,
ten ordered batches and the full ordered stream. Explicit ELK attachments
pass the same geometry assertions. The existing interface glyph and tab
route fixtures with an ELK pragma retain byte-identical SVGs.
