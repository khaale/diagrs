# PlantUML component declaration inventory

The target is the 33 declaration keywords in
`CommandCreateElementFull.ALL_TYPES` from the pinned Java PlantUML 1.2026.2
source. Each audited probe uses a Component anchor and a relation to the tested
element. The [consumer tests](../../tests/pipeline-consumer/tests/plantuml_component_symbols.rs)
check the declared kind, resolved endpoint, explicit identity, and authored UTF-8
range. Render tests parse the SVG, verify visible labels and shape ink, and decode
the same scene's PNG to check its pixels. The shape inventory tests exercise
one declaration per shape. The table records the remaining coverage per shape.

| PlantUML form | Verified native presentation | Pending coverage |
|---|---|---|
| `action` | Arrow-ended action outline | Exact corner rounding and nested visuals |
| `actor` | Stick figure with an external label | Actor style variants |
| `actor/` | Business slash on the stick figure | Business shorthand and actor style variants |
| `agent` | Rounded outline | Additional styles and annotations |
| `artifact` | Page mark inside the outline | Exact Java icon proportions and nested visuals |
| `boundary` | Circle and boundary bar | Side-specific external labels |
| `card` | Rounded outline | Card style variants and nested visuals |
| `circle` | Circular glyph with an external label | Additional size and label placement options |
| `cloud` | Scalloped outline | Exact upstream outline, nested visuals and corner attachments |
| `collections` | Stacked outline | Exact line offsets and rounded corners |
| `component` | Existing component symbol and label | Component style variants |
| `control` | Circle and control arrow | Exact arrow and external-label placement |
| `database` | Cylinder and lid, with selector colors, resolved relations and a targeted note | Nested visuals and alternate skin settings |
| `entity` | Circle with a baseline | Exact baseline and external-label placement |
| `file` | Folded page corner | Exact rounding and nested visuals |
| `folder` | Tab outline and nested element identity | Exact curve and title arrangement |
| `frame` | Header tab and outline | Exact title sizing and nested visuals |
| `hexagon` | Six-sided outline | Exact proportions and nested visuals |
| `interface` | Existing circular glyph and external label | Socket-decoration syntax |
| `label` | Text with a transparent shape area | Additional label positions and styles |
| `node` | Box with depth edges in Component blocks | Exact face proportions and nested visuals |
| `package` | Existing package outline and label | Upstream tab and package style variants |
| `person` | Head and rounded body | Exact geometry and multiline label placement |
| `port` | Existing boundary port with owner and label | Additional placement options |
| `portin` | Existing input port with owner and label | Additional placement options |
| `portout` | Existing output port with owner and label | Additional placement options |
| `process` | Chevron outline | Exact proportions and nested visuals |
| `queue` | Horizontal cylinder and rim, with selector colors, resolved relations and a targeted note | Nested visuals and alternate skin settings |
| `rectangle` | Existing outline and label | Nested visual and style variants |
| `stack` | Outline with stacked side detail | Exact offsets and nested visuals |
| `storage` | Rounded capsule | Exact corner geometry and nested visuals |
| `usecase` | Ellipse and label in Component blocks | Exact proportions and multiline placement |
| `usecase/` | Business slash within the ellipse | Business shorthand and exact slash placement |

The audit also checks bracketed components, lollipop interfaces, colon-delimited
actors and parenthesized use cases. A Sequence block still treats its database,
queue, actor, boundary, control, entity and collections declarations as
participants. A Deployment block still lowers its nodes and artifacts into its
own model. A declaration after an unadorned reference upgrades the original
provisional ID and preserves the existing relations. Java rejects the tested
forward-reference case when the later queue declaration changes the type and
containment of the provisional element.

Inspection v2 emits each symbol's typed kind and identifies actor or use-case
shorthand endpoints. V1 keeps its existing closed schema. Its AST reports a
located recovery entry for the new declaration syntax, and its model projects
each new symbol as a rectangle while retaining its ID, containment, name and
origin. Multiline component declarations retain a contiguous authored range
when they come from one source snapshot and expansion context.

The external Spring Boot fixture uses three declarations, `DB`, `Cache` and
`MQ`. Analysis retains their names, kinds, source ranges, seven incoming
relations and the notes on Cache and MQ. Removing only the DB declaration leaves
its related implicit interface as the negative control. The original source
retains its Cerulean theme directive. With the default resource grants, the
renderer produces a partial preview with one permission diagnostic. With only
the bundled-library grant, the same source renders with Cerulean and analysis
is complete with zero diagnostics. The external client fixture uses
multiline folder labels and nested databases in a Component block. Its six
socket links still have located unsupported diagnostics.

Run the inventory and the optional unchanged external cases through the public
Rust API. The external files stay in the supplied local fixture directory.

```sh
cargo test --locked -p pipeline-consumer --features render --test plantuml_component_symbols
DIAGRS_ROUTING_FIXTURES="$HOME/.bb/thread-storage/external-plantuml-routing" \
  cargo test --locked -p pipeline-consumer --features render --test plantuml_component_symbols -- --ignored
```
