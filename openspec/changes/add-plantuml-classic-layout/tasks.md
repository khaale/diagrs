## Implementation and acceptance

- [x] 1. Establish pinned conventional and ELK comparisons for representative structured UML graphs. Verify directions and authored constraints in the measured input before comparing backends.
- [x] 2. Add the optional Graphviz adapter using dynamically loaded `libgvc` and the existing structural layout contract. Verify geometry and plugin discovery with a supported install and diagnostics with missing libraries or plugins. Use public synthetic comparisons to evaluate containment, ports, relative order, label clearance, and route readability in SVG and PNG.
- [x] 2.1 Preserve cubic routes from Graphviz through structural placement and the shared scene. Use an edge with non-collinear control points to verify SVG cubic commands and matching PNG curvature. Verify arrowhead orientation, endpoint anchors, and existing ELK polyline output.
- [x] 3. Decide the shipping backend and default by host from the comparison results. Verify unannotated structural blocks, explicit ELK pragmas, one-call overrides and unavailable engine diagnostics.
- [x] 4. Publish supported host and family coverage, run strict validation and rerun the batch regression gate where available.
- [x] 5. Integrate pinned Rust Graphviz through the shared DOT and JSON geometry path. Preserve the native Graphviz option. Record dependency, licensing and package-size implications and verify native and WASM builds.
- [x] 6. Compare native Graphviz and Rust Graphviz on identical generated DOT, including clusters, explicit ports, labels, directions and cubic endpoints. Compare the rendered results with ELK and pinned Java PlantUML, including visual holdouts.
- [x] 7. Enable Rust Graphviz automatically for the verified simple PlantUML structural profile. Verify ELK fallback, explicit overrides and stable batch output. Preserve prior render successes and explain expected visual changes.
- [x] 8. Publish the backend and host coverage. Run strict OpenSpec validation, Luna High verification and Sol High review before a local commit.
- [x] 9. Replace the simple-graph heuristic and implicit fallback with Rust Graphviz as the fixed PlantUML structural default on hosts that ship the backend. Preserve explicit engine precedence, diagnose failures from the selected engine and preserve other family and notation defaults.
- [x] 10. Update native, browser and library tests for the fixed default, including nested graphs, ports, cycles, explicit ELK and failed placement or export. Record the oversized PNG behavior.
- [x] 11. Compare nested and constrained renders at native size. Replay the default and explicitly granted portal profiles, verify ordered batch parity and document scope, visual changes and any regressions.
- [x] 12. Run strict OpenSpec validation, Luna High verification and Sol High final review before a local commit.

## PlantUML layout fidelity follow-up

- [x] 13. Capture pinned Java DOT for mixed-axis arrows, nested groups, disconnected classifiers and orthogonal routes. Compare the same synthetic graphs through both diagrs Graphviz implementations and ELK.
- [x] 14. Preserve the PlantUML diagram rank axis and lower local arrow directions and track lengths to per-edge constraints. Verify horizontal and vertical relations in one diagram, explicit overrides and mixed-axis nested groups. Match the verified grid placement for eligible disconnected classifiers.
- [x] 15. Carry `skinparam linetype ortho` into Graphviz routing and verify actual route geometry and labels. Keep explicit `!pragma layout elk` effective. Place vertical actor attachments below the caption when appropriate and retain explicit lateral and port attachments.
- [x] 16. Verify representative SVG and PNG pairs at shared scale, preserve replay coverage and ordered batches, document expected changes, and pass strict validation, Luna High acceptance and Sol High review before a scoped commit.
