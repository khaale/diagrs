# notations/plantuml/c4-container-input Specification

## Purpose
Let catalog consumers inspect an interaction authored with PlantUML's standard C4 container macros.

## Requirements

### Requirement: C4 container inventory and source navigation

For a supported document using `!include <C4/C4_Container>`, `Person`, `Container` and `Rel`, the frontend SHALL expose the elements' C4 roles, aliases and titles, the resolved relationship and its label. Each of these model objects SHALL point back to its authored macro invocation.

The frontend SHALL resolve each call against the loaded definitions and derive structural kinds, stereotypes and relations from the expanded PlantUML commands.

#### Scenario: Catalog lookup from an unchanged C4 document

- **WHEN** a document declares person `U`, container `Api` and the relation `Rel(U, Api, "calls")`
- **THEN** a consumer using structural queries with presentation disabled finds one person and one container by alias and title, finds a relationship from U to Api labeled “calls”, and can select the three respective call sites in the user's document.

#### Scenario: An include defines its own meaning for a familiar name

- **WHEN** a separate document includes a local procedure named `Person` whose body emits a rectangle with the stereotype `<<service>>` and invokes it once
- **THEN** structural queries return the generated rectangle with the service stereotype and its authored invocation span. The name of the procedure contributes no person role.

### Requirement: Bundled C4 external container

The frontend SHALL expand verified Container_Ext calls against the pinned bundled definition when the caller grants the required bounded library permissions. It SHALL retain the external container role, authored call origin and resolved relationships and render the verified default presentation.

#### Scenario: An external container calls an internal container

- **WHEN** a C4 block includes C4_Container and relates an external container to an internal container with all required grants
- **THEN** inspection exposes both roles, endpoints and authored invocation origins, and rendering distinguishes their defaults

#### Scenario: A required permission is denied

- **WHEN** a caller omits a required permission
- **THEN** the frontend reports the existing policy diagnostic and retains applicable source origins
