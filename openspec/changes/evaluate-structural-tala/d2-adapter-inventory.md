# D2 adapter and pass inventory

The Go source reference is D2 v0.10.1 at `fa801c8009c316d37bbbac3fa0a1e3b677445ab2`.
The Rust reference is d2-rs at `3d5c615d23b8b567373c6f9fedc28df4adac03c8`.
The harness receives the structural presenter's resolved view alongside its
measured graph. Both are produced before layout and remain authoritative
for text, visual styles, occurrences and paint. The harness imports only
placed geometry and diagnostics. Production uses its existing engines.

## Preparation and patching

| Pinned D2 source | Structural mapping and limits |
|---|---|
| `d2talalayout/adapter_validate.go`, `adapter.go` | Preserve depth-first authored sibling order, containment, independent node/edge inventory and occurrence identity. Reuse Rust's FNV-1a and deterministic collision spill allocator with diagrs occurrence keys. The engine validates the projected graph. D2 AST keys, raw Go scalar errors and serialized graph limits are reference concerns. |
| Node width, height, shape, hierarchy and direction | Use measured bodies and header insets, existing fixed ELK bounds in routing mode, and the graph's authored or default direction. Map measured circles and the nearest TALA outlines for cylinders, queues, clouds, hexagons, folders, pages and ovals. Diagrs subsequently clips to its own outlines. A frame tab, UML component tabs, noncircular actor/boundary glyphs, account cards and other unmatched symbols use measured envelopes. There is no equivalent root hierarchy flag, per-container flow directive, authored x/y pair, independent D2 width/height request, or D2 `near` key in this view. The authored minimum width is already represented in measured geometry. |
| Node labels, decorations, sizing and visibility | Transfer the measured label-band envelope and indicated top alignment, and retain the separate centered interface-caption obstacle. Measured component badges and symbol decoration affect the body or header envelope. D2's outer icons, font density remeasurement, 3D/multiple modifiers, fill patterns, animation and sequence step paint are unavailable as equivalent fields. The presenter retains text bands, actual badge and tab geometry, style and note placement. Passing a D2 font size to enable density scaling would make the engine's text dimensions disagree with the text painted by diagrs. |
| Node outline, paint, link and opacity | Carry the declared width independently of painted outline extent, actual radius, active shadow, object navigation link, and clear-body/label visibility. Link colors or underlines alone do not declare object navigation. Fractional widths are passed to the rendered-width setter, and the original scalar is visible to the hierarchy visibility gate. The Go authored width validator accepts integer widths, so a fractional outline cannot claim a complete Go style inventory. A diagonal corner and a PlantUML sprite are presenter geometry. Unpainted containers and layout-only groups retain structural identity. |
| Edge direction, arrowheads, visibility, labels and minimum dimensions | Transfer semantic arrows and annotation sizes in source/target order. The Component frontend already normalizes a left arrow's semantic endpoints. The Rust API also handles source-only arrow reversal, label mirroring and the restored route direction, without exchanging occurrence identities. The D2 `arrow` declaration approximates the open PlantUML head. The ordinary triangle fan-lane rule requires a different head, and the hierarchy visibility trial rejects explicit arrowhead records as it does in Go. D2 has no exact PlantUML socket, independent head-paint or layered parallel-stroke equivalent. Carry resolved shaft paint, extent, opacity and exact dash-pair identity for style comparisons. A clear shaft can retain painted heads, main or endpoint labels, and parallel strokes. That case keeps the edge visible and preserves its label clearance instead of translating clear paint into whole-edge opacity zero. D2 renders dashes from a scalar and diagrs paints its own ink/gap lengths. Reuse TALA's main-label padding and per-head maximum-extent plus padding. No synthetic sequence overhangs or animated icon footprints are supplied. Hidden placement-only edges, per-edge directional preferences, `norank`, track links and compound terminals lack matching TALA guarantees. Required sides produce an error. |
| `RouteEdges`, `buildRoutePatch`, `patch.go` | Import ELK top-left positions and exact width/height, existing routes and measured labels. Use an ordered selection for the optional public trials. The D2 format stores a label relative to the route and has no arbitrary absolute origin. Compare route-relative projections on the imported segments and record the smallest tested origin error in pixels. Keep exact ELK labels, route subpaths and notes on unselected relations. Verify every returned body coordinate and size before importing routes. The projection of an existing ELK curve available to the router is its sampled polyline. D2's visual curve and arrow trims belong to its own renderer. |
| D2 SQL columns, explicit ports and member rows | TALA's normal ports are shape-generated candidates, with no arbitrary coordinate- or stub-lock API. SQL columns select fixed positions from the table shape. For `n` columns, a side row `i` is at fraction `(i + 1.5) / (n + 1)` of height with the reference's percentage and pixel rounding, not the measured text row's offset. A square authored component port has its own occurrence, face, label and stub. A PlantUML member row attaches at the measured row center with an outward stub. The harness will not approximate either as a SQL row, fake obstacle node or snap-and-splice. Any relation requiring those anchors fails explicitly in both modes. |
| `d2layouts.LayoutNested`, grid, sequence and near dispatch | The same ordinary structural call supports recursive hierarchy, compounds, and ELK-provided fixed placement. D2 specialized extraction and reinjection, partial-layout flags, grid fitting, sequence lifelines/steps and constant-near placement depend on D2-specific graph kinds. There are no equivalent constructs in the measured structural view. Diagrs has separate sequence and other family pipelines. Board alignment, continuity, lifecycle transitions and cached layout reuse are outside a single structural view. |
| `d2graph/layout.go`, `d2exporter`, `d2target`, `d2svg` | D2 traces to its rendered outlines, resolves theme paint, arrow size, rounded bends, shared shafts, label placement and crossing/label masks in presentation. Diagrs reuses D2's route-label position math with the transferred shaft width and uses its own presenter for outlines, glyphs, intersections, titles, labels, stroke, notes and export viewport. D2-specific marker trims, rounded corners and crossing masks are not copied into the shared presenter. Counts use root-space layout geometry before these two presenters apply their respective paint. |

## Engine passes

The harness calls the Rust implementation's `Engine::layout` or
`Engine::route_edges[_selected]` once per attempt. It does not duplicate
the solver, relax its quality checks, or request a seed race for standalone
routing. The Rust candidate report supplies the completed seeds, selected
seed, pass and scores. The exposed final pass field is zero for this API and
does not identify the last internal optional proposal.

| Stage | Applicability |
|---|---|
| `layout.go`, `placement_axes.go`, `compound_candidate.go`, `compound_routes.go` | Run the ordinary seed pipeline (sizing, containment, tree/hierarchy or ordinary placement, packing, port and visibility-graph routing, labels and normalization). Then the engine can trial alternate placement axes, compound placement and preservation of valid interior routes. The eligible candidates are scored and invalid geometry can be rejected. |
| `compact_hierarchy.go`, `flexible_ranks.go`, `loop_clearance.go`, `nested_hierarchy.go`, `parallel_bands.go` | Rust owns compact ranks/channels, flexible ranks, loop clearance, nested hierarchy and parallel band trials. Applicability depends on the selected topology and hierarchy budget. Flexible ranks and loop clearance additionally depend on the style gate. |
| `selected_routes.go`, `sibling_order.go`, `visibility.go` | Rust owns equivalent slot order, hierarchy corridors and fan ports, ordinary label lanes and detours, labeled pair lanes, ordinary fan lanes, visibility trials, sibling fans, and tight triangle-turn opening. Route mutation is conditional on inventory, style and geometry. Gate admission alone never promises a mutated route. |
| Whole-board finishing | Rust owns pinned-near, pinned-frame, isolated frame and crowded caption clearance, packed-tree passes, step-connector decorations, grouped/flat handoffs and centered branches. D2 fixed pins, near and step semantics are absent in the Component view. Unconditional availability in the API does not make an optional trial applicable to every fixture. |
| `RouteEdges` | Runs visibility-graph search against frozen geometry, clears and routes requested edges in order, then performs loop handling, bend optimization, simplification, separated route/label placement and other standalone stages. The standalone wrapper only invokes the optional ordinary fan-lane refinement after the style gate. It does not invoke full-layout post-selection placement or hierarchy passes. Unselected routes are topology and label obstacles and their published geometry is copied unchanged. |

Go and Rust admit ordinary refinement only with a nonempty inventory at
most 256 nodes and 256 edges and standard geometry-affecting paint.
Resolved PlantUML 1 px widths and the styled control's 4 px link therefore
exclude it. The public fan control supplies real 2 px shapes and edges,
with no custom radius, icon, link or shadow. That admits the style gate,
but open arrows are insufficient for the narrower two-bend triangle arrival
rule. Bare Rust graphs can establish that no style was supplied, so they
may pass the style gate as default inputs. They still lack the original
stroke and head metadata. Neither of these cases establishes actual
lane movement in PlantUML. The pinned Go `TestOrdinaryFanLanes` verifies
movement for eligible triangle, parallel and rotated arrangements, and
preservation for bidirectional, blocked, unselected and hierarchy cases.
