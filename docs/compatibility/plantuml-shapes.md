# PlantUML shape coverage

Baseline: diagrs `3dcd380` and Java PlantUML 1.2026.2. The component-context inventory covers all 33 keywords in `CommandCreateElementFull.ALL_TYPES` from the pinned Java sources. It also exercises the four documented shorthand declarations and eight sequence participant variants. Java produced an SVG for each of the 45 probes. This inventory covers named structural symbols and participant glyphs. Class decorations, Activity control nodes, skin-dependent variants, sprites and library macros have separate contracts. [Deployment symbols](https://plantuml.com/deployment-diagram) · [Component syntax](https://plantuml.com/component-diagram)

Each structural probe declares an anchor component, a second element named “Inventory item” with alias X, and a directed relation from the anchor to X. Port probes put X inside an owning component. A surviving edge alone cannot establish shape support. Check the explicit declaration, display name, model kind, ownership and rendered outline.

| Component-context declaration | Observed result |
|---|---|
| component, rectangle, interface, package | Explicit matching model kind, complete block, SVG produced. Package style and container variants require separate visual evidence. |
| port, portin, portout | Explicit port with the corresponding direction and an owning component, SVG produced. |
| action, actor, actor/, agent, artifact, boundary, card, circle, cloud, collections, control, database, entity, file, folder, frame, hexagon, label, node, person, process, queue, stack, storage, usecase, usecase/ | Partial block. The declaration is lost and the relation creates an implicit Interface named X. This can change the label, selector, attachment point and shape. |
| Bracketed component, interface written with empty parentheses | Explicit matching model kind and SVG. |
| Actor written between colons | The mixed probe dispatches to Activity and reports three diagnostics. |
| Use case written between parentheses | The mixed probe produces an implicit Interface. |

Dedicated Deployment and Use Case models have their own acceptance fixtures. The mixed component-context failures above should be tested independently of those fixtures.

## Sequence glyphs

The baseline produced one byte-identical SVG for all eight declarations with the same participant name, alias and message. Since `ec9779b`, participant, actor, boundary, control, entity, database, collections and queue each produce a distinct glyph in SVG and PNG. Visible footboxes repeat the matching glyph. All eight were compared at native size with PlantUML 1.2026.2. [Glyph layout and verification](../../crates/layouts/sequence/README.md#participant-heads-and-footboxes)

## External diagram acceptance

The [acceptance runner](../../tests/compatibility-examples/README.md#external-plantuml-and-shape-acceptance)
replays the shape inventory and pinned external examples into a local comparative
gallery. Its [reviewed snapshot](../../tests/compatibility-examples/acceptance-baseline.json)
records the observed results, including partial models and missing images.
In the original routing comparison, Python ETL still had a partial model when
diagrs failed to render it with “Expected 3 hierarchical ports, but found only
0.” The latest snapshot records the result of replaying those same bytes after
the native ELK retry was integrated.

Use unchanged upstream inputs with pinned revisions and resource grants recorded per run. Prefer an actual Java ELK result for structural routing. Keep source origins, diagnostics and missing previews visible.

- For the Spring Boot fixture verify the PostgreSQL and Redis cylinders, RabbitMQ queue, authored labels and attached notes. Verify bundled Cerulean with explicit permission and test the authored style overrides. Record grant denial separately.
- For E-commerce and Microservices verify element kinds, package membership and endpoint identities before comparing crossings and bends. Retain the existing architecture fixture with zero proper crossings. Use the 141-edge enterprise graph to check runtime and behavior at scale.
- For Python ETL require a successful layout of the hierarchical graph. For Client Application verify component-family selection before measuring geometry.
- Compare native-scale SVG and decoded PNG for label clearance, glyph recognition, stroke styles and legible note placement. Geometry may differ from Java. Record per-example results so improvements on one graph cannot conceal regressions on another.
