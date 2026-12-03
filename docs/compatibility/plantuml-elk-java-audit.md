# PlantUML Component ELK adapter audit

The reference is PlantUML 1.2026.2 with Java ELK Layered 0.10.0, as
identified by the executable JAR's embedded Maven metadata. Compare it
with diagrs `e5c6630` and the locked Rust `elk-layout` 0.12.3.
The executable SHA-256 is
`7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f`.
The corresponding source artifacts are
`net.sourceforge.plantuml:plantuml:1.2026.2:sources` and
`org.eclipse.elk:org.eclipse.elk.alg.layered:0.10.0:sources`.
PlantUML source locations below are in `net/sourceforge/plantuml/elk`.
The comparison uses SVG to count shafts and native PNG to inspect visible
results. Exact coordinates depend on the layout engine and the presenter.

## Rules already adopted

| Boundary | Pinned Java behavior and diagrs policy |
|---|---|
| Compound geometry | `CucaDiagramFileMakerElk.printAllSubgroups` (lines 368–397) uses hierarchical placement with 15 px sides and bottom and top padding of `15 + max(25, headingHeight)`. The cluster label is a traversal placeholder. diagrs uses the padding and retries a measured title-width deficit. |
| Ranking and ordering | `createFile` defaults to vertical flow and `manageAllEdges` iterates the diagram's link list. diagrs uses the vertical default and PlantUML ranking endpoint order, with authored orientation and attachment constraints preserved. With no explicit adapter override, Layered supplies `LAYER_SWEEP` through `LayeredMetaDataProvider`. |
| Measurement | `prinEntity` measures rendered entity images and `manageSingleEdge` uses the label block's measured dimensions. The label block applies `maxMessageSize` and a one-pixel margin. diagrs measures its own cards and text, including authored width and line breaks, and prepares single-target node note bodies in the ranked graph. |
| Presentation | `MyElkDrawing.drawU` (lines 109–113) paints clusters, nodes and then links. `MyElkCluster.drawSingleCluster` draws decorations independently of shafts. `MyElkEdge.drawU` uses ELK section points and corrects terminals against their painted shapes and markers. The Spring Boot Java stroke passes through both measured heading areas. diagrs allows the same crossings and retains its own protection for cards, ports, note bodies and relation labels. |

## Controlled request replays

Spring Boot's captured common request reproduces its raw Rust ELK result
within 0.00001 px. The paired Java graph was mapped by the compound tree
and all endpoint pairs were checked. Each variant changes one input
dimension on that Rust request while retaining the other fields. The
counts omit the note leaders.

| Variant | Observation | Scope of evidence |
|---|---|---|
| Nearest common container for each edge | Java stores ten internal edges inside three groups, in sets of 3, 4 and 3. Moving those edges out of the Rust request's root changes zero positions and zero routes. | Verified graph ownership rule. The geometry result covers one graph. |
| Java emitted edge order | Reordering the Rust edge list using the matched Java emission order changes zero positions and zero routes. | Verified emitted order. Recursive serialization order and the order in which the graph is created can differ. |
| Leaf placeholder | Add the centered `X` label of measured width and measured height minus 10 px from `prinEntity`, using diagrs dimensions. It changes zero positions and zero routes. | Verified input detail. Existing placed glyphs use their real external label envelope. |
| Edge label inline metadata | Removing the edge property in captured #002, #098 and #119 inputs changes zero positions. Moving it onto the label changes all three. Java sets the property on the edge. `LabelDummyRemover` reads it from the label. | Verified on three inputs. Moving the property to the label would change layout behavior. Placeholder strings in ELK are distinct from diagram text. |
| Java dimensions | Substitute the Java card, note and label boxes. This moves 41 nodes and changes all 36 non-note routes. Proper crossings remain at 12 and bends increase from 82 to 88. | The measurement policy is transferable. Absolute font and glyph sizes belong to each presenter. |

Enterprise differs between Java and Rust even when both receive the same
captured JSON. The difference remains in a replay without its note
nodes. The adapter experiments do not attribute that engine difference
to edge ownership, ordering, or measurement.

## Relation note qualification and remaining family scope

### Relation note participation verified in a paired render

`CucaDiagramFileMakerElk.getLabel` (lines 236–252) combines the measured note block and
edge label on the authored side before submitting one ELK label.
`MyElkDrawing.getLabel` draws the composite. In the following probe
the length of the vertical shaft rises from 59.31 px (without the note)
to 90.62 px in Java. At `e5c6630` both diagrs variants measure 57.60 px
because the presenter places the relation note after layout.

```plantuml
@startuml
!pragma layout elk
component Controller
component Repository
Controller --> Repository : reads
note right on link
  Fetches data from the read replica.
  Falls back to the primary database.
end note
@enduml
```

Render it with and without the four-line note block using Java
`-pipe -tsvg` and diagrs `render --notation plantuml --format svg -`.
Measure the relation path from the source exit to the target tip, omitting
markers and any note leader. The subsequent adapter increment reserves the
composite using diagrs dimensions and its existing leader gap. Its shaft
measures 85.60 px with the note and 57.60 px without it. The composed
label can be laid on either side of the shaft by Layered. If a standalone
note would be on the wrong side of the actual shaft midpoint, diagrs
tries its usual adjacent placement on the authored side. A blocked note
body or foreign shaft crossing can still trigger scene placement through
compatibility recovery.

### Two labels on one endpoint verified in the Class oracle

`manageSingleEdge` sizes each tail or head label from the quantifier if
present and otherwise from the role. `MyElkEdge.drawRoleLabel` (lines
279–316) positions a second role on the other side of the shaft with 2 px
clearance. The pinned Java SVG draws all four endpoint texts in the
following probe. diagrs identifies the Class family and reports the
relation command outside its supported subset.

```plantuml
@startuml
!pragma layout elk
class Customer
class Order
Customer "1"/buyer --> "0..*"/orders Order : buys
@enduml
```

Java's Class command populates both fields. Its Component description
command populates only quantifiers. With two explicit components,
`Controller "1" --> "0..*" Repository : reads` draws both quantifiers
under pinned Java ELK, and diagrs reports an unrecognized relation.
Transfer of the paired endpoint treatment requires Class syntax coverage
and a measured representation for both fields. The multiplicity-only
Class control, `Customer "1" --> "0..*" Order : buys`, renders both texts
in Java and diagrs. Its SVG and PNG remain unchanged in the Component
adapter increment.

### Hypothesis for engine-level convergence

Different crossing choices on the same Enterprise request may depend on
a Layered version or tie-breaking difference. A matched-engine-version
replay with intermediate layer and port order would be needed to isolate
it. This remains independent of the verified adapter rules.
