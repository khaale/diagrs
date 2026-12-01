## Context

The first test diagram has nested packages, ports, a long Cyrillic label and a hidden directional link. Use view identities to carry source associations from model to scene.

## Decisions

Build on the public rendering path from M1a. Its consumer remains a regression test for extension authors and can now render through a production exporter.

**Resolve styles and measure labels before layout.** PlantUML owns dialect precedence and supplies source-linked presentation data. The structural family's optional presenter applies it to visible occurrences and measures the resulting labels. Share line breaks and font metrics with scene construction.

Put reusable measurement, geometry, scene, pixel buffer and export contracts in `crates/diagrs-graphics/`. The structural presenter lives in `crates/families/structural/` behind its presentation feature. The candidate adapter in `crates/layouts/elk/` consumes the family contract. The facade composes these and the independent `crates/formats/svg/` and `crates/formats/png/` adapters. The default PNG rasterizer can depend on SVG and resvg. Keep core contracts upstream of all concrete adapters.

**Expose configurable family-specific layout engines.** A caller supplies an engine or uses a family default. Try the Rust ELK Layered adapter against the compound-graph fixture. Compare with dot if required behavior fails before choosing the default.

Normalize native backend geometry in the adapter. Nodes, port anchors, labels and routed sections can arrive in different local frames. Resolve each frame into root-view logical pixels once and keep view occurrence IDs on the returned geometry. Follow occurrence-to-model links through the original view. The exporter can then consume any placement without knowing its backend.

**Export the same placed scene as SVG and PNG.** Construct paint primitives with view identities. Start with SVG output and PNG rasterization from that SVG.

Keep the family presenter, layout engine, raster backend and output encoder independently selectable. The presenter contributes shape measurements before placement and paints them afterward. The PNG adapter can use the default SVG-backed rasterizer or a caller's scene-to-pixels implementation. The [module map](../../../../docs/module-architecture.md) identifies contract owners and dependencies.

## Visual reference for PlantUML structural diagrams

Use the pinned PlantUML + ELK rendering of the same source as the visual reference for the default structural layout. Compare at the same scale. Aim for comparable proportions, readable labels and groups of connectors that a reader can trace from source to target. Exact coordinates may vary with fonts and engine versions. If Java ELK fails on a fixture, record the failure and label any conventional PlantUML rendering separately.

Follow the reference when constructing the ELK input for attached notes. Supply measured note bodies and attachment edges before routing, preserve authored targets and sides, and use the resulting placement when painting. If a full note-aware layout exceeds clearance or routing budgets, place the measured attachments around the accepted structural placement. Keep the existing relationship routes fixed. Keep these layout objects out of the component inventory. Distinguish measured text from empty upstream edge-label records when testing their influence.

For changes to dense routing, compare named groups of related edges in the raw ELK output and in the finished diagram. Inspect lane order, visible gaps, crossings, headings and note clearance at native scale. A lower total bend or crossing count alone is insufficient to accept a change that makes individual connectors harder to follow. Use the paired Spring Boot and Services examples to exercise this criterion.

## Risks and trade-offs

Geometry varies by backend and font. Use fixed test fonts and check placement invariants such as port attachment, label clearance and relative order.
