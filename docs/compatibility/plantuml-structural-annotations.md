# PlantUML package headers and structural annotations

Comparison target is Java PlantUML 1.2026.2. The original probes verify the measured labels, attachment sides and rendered glyphs in SVG and native PNG. [Digest-pinned oracle](../../tests/plantuml-baseline/README.md)

| Fixture | Verified behavior |
| --- | --- |
| [Default Component packages](../../tests/pipeline-consumer/fixtures/annotations/packages/default.puml) | Populated packages draw the display name in a measured tab. An empty aliased package uses its alias in the tab and its display name below the rule. An empty unaliased package uses one label. Nested packages retain their children. A compound folder puts its authored title in the tab and its stereotype beneath it, and retains the authored fill. |
| [Rectangle style and authored folder](../../tests/pipeline-consumer/fixtures/annotations/packages/rectangle.puml) | The rectangle setting draws a rectangular populated package. Empty packages still use folder glyphs, and an authored folder keeps its own header. Unconnected sibling packages can use an invisible rank constraint in Graphviz. Connected packages retain their own edges. |
| [Class rows](../../tests/pipeline-consumer/fixtures/annotations/packages/member-rows.puml) | Class resolves quoted multiline side notes against the displayed prefixes of styled prose rows. The last matching prose row wins in the repeated-prefix probe. Declared fields and method signatures continue to resolve. The pointer ends at the card edge on the measured row center. Graphviz reserves a separate lane beside a card for multiple member notes on the same side. |

The populated package variants verified in Java are `folder`, `rectangle`,
`frame`, `node`, `cloud`, `database` and `card`. The comparison probes
each with a populated package and an empty aliased package. The rectangle and
card headers are centered, a folder or frame has a left header, and the node,
cloud and database use their respective enclosures. The model keeps its
original package and folder identities.

Single-target folded notes on a leaf component or empty package use the effective
note fill for both the body and pointer. An independently named note can use
this form when it has one eligible target. The pinned Java layout can leave a
direct note independent when its position prevents a short pointer. Populated
group notes and named multi-target notes retain dashed leaders. Class and Object
direct callouts continue to use filled pointers. The Class row checks cover
plain and styled quoted targets, overload spelling, and a relation leaving the
enclosing package. [Named leaf note](../../tests/pipeline-consumer/fixtures/annotations/packages/named-leaf.puml) · [Class package shelf note](../../tests/pipeline-consumer/fixtures/annotations/packages/class-group-note.puml) · [Earlier Class and Object callout probes](plantuml-note-callouts.md)

## Limits

Exact Java spacing, rank order and curve geometry vary by backend. ELK uses
its own placement and the shared collision-aware note painter. The dense
Graphviz member-note lanes have dedicated clearance. Inline qualified Class
member notes and package styles beyond the listed variants are outside the
verified subset.

## Reproduce

Run the paired export with a native Graphviz installation and the pinned JAR.
Pass a starting CLI with `--before` to include before images.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p diagrs-cli
python3 -B tests/plantuml-style-cascade/structural_annotations.py \
  --jar /path/to/plantuml.jar --diagrs target/debug/diagrs \
  --output /tmp/diagrs-structural-annotations
DIAGRS_TEST_NATIVE_GRAPHVIZ=1 CARGO_INCREMENTAL=0 cargo test --locked \
  -p pipeline-consumer --features render,classic-layout,sequence-render \
  --test plantuml_classic_layout --test attached_notes
```
