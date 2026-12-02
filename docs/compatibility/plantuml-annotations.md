# PlantUML document annotations

[Support matrix](plantuml.md) · [OpenSpec change](../../openspec/changes/complete-plantuml-annotations/proposal.md)

The oracle is the [pinned Java PlantUML 1.2026.2 JAR](../../tests/plantuml-baseline/README.md), build `bb8550d`. The inventory follows the common commands and the family-specific note factories. It records acceptance and visible behavior independently of diagrs. [Common commands](https://plantuml.com/commons) · [Sequence](https://plantuml.com/sequence-diagram) · [Class](https://plantuml.com/class-diagram) · [Timing](https://plantuml.com/timing-diagram)

| Host | Verified forms and behavior |
| --- | --- |
| All nine UML families | Inline and multiline title, header, footer, caption and legend. Headers precede titles. Top legends follow the title and precede the graph. Bottom legends precede captions and footers. The last applicable declaration of each band wins in the exported image. Explicit header, footer and legend alignment applies to the measured viewport, including when a legend widens it. |
| Sequence participant and spanning notes | Inline and multiline `note left/right of`, bare participant side notes, `note over` on one or two targets, and `note across`. Across uses all displayed lifelines and reserves a row in its authored branch. Named note targets can introduce an implicit participant, as message endpoints can. `hnote` and `rnote` supply hexagonal and rectangular note outlines. |
| Sequence message notes | Targetless left and right notes accept inline fills and multiline content. They attach to the latest eligible message, including at the first fragment branch, or to the fragment when authored after its closing command. A branch separator or a genuinely message-free prefix suppresses the callout in the pinned probes. |
| Class and Object | Side notes on previously declared entities and the latest classifier or instance, including brace-delimited entity notes. Class resolves dot-qualified names in their authored package scope. Multiline Class `left/right of Owner::member` can identify a field, method name or quoted signature. A known owner with a missing member retains the note command and omits the visual callout, as Java does. Both families support right-aligned rich legends with `endlegend` and `end legend`. |
| Component, Deployment and Use Case | Side notes on supported entity declarations. Standalone notes can declare an alias. Plain dotted connections link a uniquely named note to semantic entities and leave the relationship inventory intact. The same named-note path is available in Class and Object. |
| Structural UML, Component and State | Inline and multiline `note on link` and explicit side variants attach to the preceding visible relationship in the authored order. Their model association uses the relationship rather than an endpoint. State also supports named-state side notes. |
| Activity | Current Activity inline and multiline left and right notes bind to the preceding node. Floating notes use the same positioning and omit the leader. The tested legacy side and relationship forms bind to their corresponding Activity node or flow. |
| Timing | Inline and multiline top and bottom notes retain the lifeline and active time cursor. The pinned concise lane paints the note at that time. The tested robust lane retains the timestamp and omits the note paint. |

Located negative controls cover inline Class `A::member`, a double-colon namespace target, unknown named Class targets, a relationship note without a preceding relationship, incomplete text blocks and denied image resources. Independent sibling blocks still analyze and render. Shared Creole measurement, link policy and image grants apply to the annotation bodies. [Creole scope](plantuml-creole.md)

The open inventory includes the Sequence parallel and deprecated merge prefixes, additional annotation stereotypes, header/footer command aliases, and named-note connectors with arbitrary arrows, labels or duplicate scoped aliases, and implicit side notes whose preceding entity is another note. Class member attachments cover supported semantic member declarations and tested signature spellings. Timing coverage follows the existing explicit-time and lifeline subset. Geometry and routing can differ from Java.

## Executable evidence

The original synthetic placement example verifies a three-lifeline branch, inline and table notes, bare participant notes, both colored message sides, separate Class occurrences with the same simple name, and Class/Object legends. The band example verifies overrides, top legend placement, State transition notes, Activity notes and concise Timing notes. Each page shows the exact input and paired Java and diagrs outputs. [Placement example](examples/annotations-placement.md) · [Band example](examples/annotations-bands.md)

The public consumer tests verify semantic inventories, byte ranges, note associations, band ordering and bounds, note fills, and recovery. The gallery manifest records the pinned reference SVG digests. [Consumer tests](../../tests/pipeline-consumer/tests/plantuml_annotations.rs) · [Java preview manifest](examples/upstream-previews.json)
