## ADDED Requirements

### Requirement: Full TALA layout for structural views

The TALA adapter SHALL accept the measured structural view and return placement that preserves occurrences, containment, authored attachments and directed route semantics in the shared coordinate frame. It SHALL evaluate the same input deterministically under the same settings. It SHALL report unsupported required geometry and unsatisfied required constraints as TALA layout errors.

#### Scenario: Nested component graph

- **WHEN** TALA places a measured Component view with nested packages, labeled relations and attached notes
- **THEN** the shared presenter receives placed boxes and paths for the original occurrences, preserving their parentage, endpoints, label association and note attachments.

#### Scenario: Exact member or port attachment

- **WHEN** a requested TALA layout requires an exact member or port anchor outside the adapter's supported capability
- **THEN** the caller receives a TALA constraint diagnostic and no substituted route or engine result.

### Requirement: Package placement hints for TALA

TALA SHALL accept resolved package proximity, package-local flow direction and fixed top-left coordinates in logical pixels in the root view's layout frame. Proximity is a placement preference. A fixed coordinate pair is a required position.

#### Scenario: Local flow

- **WHEN** a package in a structural view supplies a direction
- **THEN** the adapter applies that direction to the package's own layout scope.

#### Scenario: Fixed position

- **WHEN** a structural view supplies both fixed coordinates for a package
- **THEN** the adapter preserves those coordinates in the placement frame or reports an unsatisfied position constraint.
