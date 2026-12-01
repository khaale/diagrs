## 1. View and layout

- [ ] 1.1 Introduce the graphics contracts and optional structural presenter. Verify PlantUML resolves competing style declarations before the presenter measures a Cyrillic label, and that changing fill alone can reuse its placement.
- [ ] 1.2 Implement the public layout selection and configuration contract. Verify precedence, unsupported options, isolated spacing overrides on concurrent calls and engine diagnostics.
- [ ] 1.3 Exercise the ELK candidate on nested clusters, explicit port sides and cross-boundary labeled edges. Record results and the default-engine decision.

## 2. Scene and output

- [ ] 2.1 Generate the placed scene and SVG. Verify endpoint identity, hidden-edge ordering and absence of its stroke.
- [ ] 2.2 Add PNG export and compare label line breaks and bounds against SVG using the same fonts.
- [ ] 2.3 Lay out a labeled edge across two containers using a caller-supplied engine. Check an exact root-space port anchor at unit scale in the scene and SVG, a spacing override isolated to one call, and view-to-model-to-source lookups for the visible component and edge with both engines.
- [ ] 2.4 Exercise the extension points from a consumer crate. Supply a presenter with a second label band, inspect its measured height, and export the scene through SVG and a test adapter. Check artifact media types and trace a painted relation to its source. Substitute a test rasterizer with padded rows and transparent pixels and check the decoded PNG.
- [ ] 2.5 Render the external test family from the analysis milestone through the generic facade with its own presenter and engine and an existing exporter. Verify a missing or incompatible engine affects only the render request. Inspect package dependencies against the module map, including the analysis-only build.
