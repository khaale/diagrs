## ADDED Requirements

### Requirement: Remaining sprite and image resources

The implementation SHALL provide the following behavior for the pinned compatibility target and preserve authored source locations.

#### Scenario: Resource forms

- **WHEN** pinned fixtures reference bundled, local and archive sprites, including scaled or tinted instances
- **THEN** each accepted and permitted form has a resolver-backed rendering with correct dimensions and source origin, or an explicitly recorded policy boundary; default-off grants remain enforced.

#### Scenario: Format boundaries

- **WHEN** Java accepts or rejects a candidate SVG or WebP fixture, or a granted resource exceeds expansion or decode limits
- **THEN** the matrix distinguishes syntax, decode, backend and policy outcomes; native and WASM verification covers each claimed format.
