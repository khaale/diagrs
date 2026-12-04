## MODIFIED Requirements

### Requirement: Selection and isolation

The layout API SHALL accept a caller-supplied implementation and choose among compatible engines in descending order of call override, explicit diagrs source override, ordinary notation engine request, application family default and library default. Call settings SHALL be isolated.

#### Scenario: One-call override

- **WHEN** two calls lay out the same view and only the first overrides the engine and spacing
- **THEN** the first uses the supplied settings, the second uses its normal selection, and both results use the same view identities.

#### Scenario: Two authoring choices in one block

- **WHEN** a caller renders a compatible PlantUML block containing a diagrs engine selector and a different PlantUML layout pragma
- **THEN** the call override wins when supplied, otherwise the diagrs selector wins, and both authored requests retain their origin.

## ADDED Requirements

### Requirement: Optional TALA layout selection

The native structural pipeline SHALL offer `tala` on hosts that ship the optional engine. Default engine selection SHALL be independent of TALA availability.

#### Scenario: Explicit request on a host without TALA

- **WHEN** a structural block selects `tala` on a host that lacks the engine
- **THEN** placement reports that TALA is unavailable and the block's typed analysis remains accessible.
