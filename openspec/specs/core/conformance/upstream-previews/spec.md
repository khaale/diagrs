# core/conformance/upstream-previews Specification

## Purpose
Compare diagrs rendering with reference renderers for equivalent inputs.

## Requirements

### Requirement: Compare equivalent inputs visually

Generated gallery pages SHALL pair each block's diagrs result with the pinned upstream result for that block. Each side SHALL identify its renderer and show the actual image when available. Diagnostics or unavailable resources SHALL be described at the affected block.

#### Scenario: C4 reference

- **WHEN** a reader opens the C4 case
- **THEN** the page shows the current diagrs SVG and the SVG produced from the same source by pinned Java PlantUML, with a working full-size link to each.

#### Scenario: Missing diagrs model

- **WHEN** the upstream renderer successfully draws a block for which diagrs cannot produce a model
- **THEN** the reference image is visible and the diagrs side identifies the missing result.

#### Scenario: Drift

- **WHEN** fixture bytes, a required resource or the checked-in reference artifact no longer match their recorded evidence
- **THEN** verification fails for the affected case.

#### Scenario: External fixture replay

- **WHEN** a reader replays a pinned external example or an authored shape probe
- **THEN** the local comparison records source identity, renderer and layout, native dimensions for available images, and semantic and visual observations for each run.
- **AND** a missing diagrs image retains its available model, diagnostics and the reason rendering failed.
- **AND** external inputs with uncertain redistribution terms and their rendered copies stay in the local output and cache.

#### Scenario: Inspect a recorded comparison

- **WHEN** a reader opens a local capture
- **THEN** both previews share a scale, native-size inspection is available, and captions identify analysis and preview status separately.
- **AND** rebuilding the HTML preserves links to the recorded assets and reports.
