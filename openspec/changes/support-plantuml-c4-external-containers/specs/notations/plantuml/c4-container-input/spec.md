## ADDED Requirements

### Requirement: Bundled C4 external container

The frontend SHALL expand verified Container_Ext calls against the pinned bundled definition when the caller grants the required bounded library permissions. It SHALL retain the external container role, authored call origin and resolved relationships and render the verified default presentation.

#### Scenario: An external container calls an internal container

- **WHEN** a C4 block includes C4_Container and relates an external container to an internal container with all required grants
- **THEN** inspection exposes both roles, endpoints and authored invocation origins, and rendering distinguishes their defaults

#### Scenario: A required permission is denied

- **WHEN** a caller omits a required permission
- **THEN** the frontend reports the existing policy diagnostic and retains applicable source origins
