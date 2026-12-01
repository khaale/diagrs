## Purpose

Allow applications to configure, select and supply family-specific layout implementations through the library.

## ADDED Requirements

### Requirement: Selection and isolation

The layout API SHALL accept a caller-supplied implementation and choose among compatible engines in descending order of call override, source request, application family default and library default. Call settings SHALL be isolated.

#### Scenario: One-call override

- **WHEN** two calls lay out the same view and only the first overrides the engine and spacing
- **THEN** the first uses the supplied settings, the second uses its normal selection, and both results use the same view identities.

### Requirement: Capabilities and diagnostics

Engines SHALL declare capabilities and report unsupported settings, unavailable selections and unsatisfied required constraints. Any substitution SHALL be identified to the caller.

#### Scenario: Incompatible request

- **WHEN** a diagram requests an engine unavailable for its family
- **THEN** a diagnostic identifies the request and family and identifies any fallback that was used.
