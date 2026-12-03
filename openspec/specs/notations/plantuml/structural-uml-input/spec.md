# notations/plantuml/structural-uml-input Specification

## Purpose
Expose Class, Object, Use Case and Deployment diagrams for programmatic analysis.

## Requirements

### Requirement: Class input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Class diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Class fixture

- **WHEN** an analysis-only consumer opens unchanged input containing classes and interfaces with members, inheritance and a labeled association
- **THEN** a consumer queries member ownership, relation kinds, endpoints and authored locations.

### Requirement: Object input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Object diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Object fixture

- **WHEN** an analysis-only consumer opens unchanged input containing objects with field values and a labeled link
- **THEN** a consumer queries instance identities, values and the link without interpreting instances as classes.

### Requirement: Use Case input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Use Case diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Use Case fixture

- **WHEN** an analysis-only consumer opens unchanged input containing actors, use cases, a system boundary and include or extend relationships
- **THEN** a consumer queries actor and use-case kinds, containment, directed relation labels and endpoints.

### Requirement: Deployment input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Deployment diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Deployment fixture

- **WHEN** an analysis-only consumer opens unchanged input containing nested nodes and artifacts linked across deployment boundaries
- **THEN** a consumer resolves deployed artifacts, containment and the typed relation to the original declaration and connection.

### Requirement: Typed descriptions in a component context

The PlantUML frontend SHALL preserve the explicit element kinds, declaration origins,
aliases, names, containment and resolved relationships of the pinned description
declaration inventory in blocks identified as Component. The structural presenter
SHALL pass the visible shape and its authored style through to SVG and PNG exports.

#### Scenario: Explicit data services in a component diagram

- **WHEN** a component diagram declares databases and a queue and connects components or notes to them
- **THEN** analysis resolves those references to the original typed declarations and their source ranges
- **AND** the renderer draws database cylinders and horizontal queues, attaching edges and notes to the corresponding silhouettes.

#### Scenario: Overlapping declaration keywords

- **WHEN** a Sequence block declares a database or queue participant, or a Deployment block declares nodes and artifacts
- **THEN** analysis retains the respective Sequence or Deployment family.

#### Scenario: Focused component glyph and socket compatibility

- **WHEN** a component fixture uses external-label glyphs, an aliased package, collections, stacks, or a socket link
- **THEN** the presenter places external labels centered below their glyphs in either flow direction and paints the package tab, sheet silhouettes and socket arcs
- **AND** analysis connects each socket link's original resolved endpoints and retains its authored location.

#### Scenario: Shape contours in a compound diagram

- **WHEN** a component diagram contains elongated cloud containers or a Person glyph
- **THEN** cloud lobes remain bounded by the placed container, and the Person head and body share a continuous contour.

### Requirement: Class and ER declaration and relationship forms

The frontend SHALL preserve the verified Class member types, colored spot stereotypes, composition and multiplicities. It SHALL recognize entity bodies and the verified crow's-foot relations in structural diagrams while retaining sequence entity participants in sequence context.

#### Scenario: Distinct structural and sequence entities

- **WHEN** an input includes an entity relationship diagram and a separate sequence with an entity participant
- **THEN** the first diagram retains its fields, relationship endpoints and cardinality markers, and the second retains its sequence participant and messages

### Requirement: Class sections and scope

The frontend SHALL retain pinned Class section separators, captioned sections, free-form member rows and declaration inheritance forms. Names and aliases SHALL resolve within their authored scope.

#### Scenario: Class members in a hyphenated package

- **WHEN** an accepted Class block uses a package with a hyphenated name or alias and a classifier with a captioned member section
- **THEN** analysis retains containment and member origins and rendering preserves section order and caption text

### Requirement: Object relationship forms

The frontend SHALL preserve authored Object field text and supported composition endpoints and multiplicities in analysis and rendering.

#### Scenario: Object composition inside a package

- **WHEN** a package contains an accepted Object composition with quoted end labels
- **THEN** the objects stay in the package and each end label and composition marker appears at its authored semantic endpoint

### Requirement: Residual Class family and mixed structural evidence

The frontend SHALL select Class when the authored evidence meets the pinned Class compatibility inventory. It SHALL preserve the declaration identity, source ranges and supported presentation of verified mixed elements in a Class block.

#### Scenario: An accepted Class block contains competing syntax cues

- **WHEN** an input contains a verified Class form alongside syntax shared with Sequence, State or Deployment
- **THEN** the block is analyzed and rendered as Class with the verified entities and relations
- **AND** standalone blocks of neighboring families retain their independent dispatch

#### Scenario: An accepted Class block mixes structural shapes

- **WHEN** a Class block contains an allowed mixed Queue or Rectangle declaration linked to a classifier
- **THEN** the relation resolves to the intended declaration and the rendered shape and source origins are preserved

### Requirement: Residual Class classifier syntax

The PlantUML frontend SHALL analyze and render classifier declaration and member forms established by the pinned compatibility inventory. Analysis SHALL preserve classifier identity, source origins and the distinction between typed members and authored display rows.

#### Scenario: An accepted Class block combines typed and display syntax

- **WHEN** a Class block combines a verified residual classifier or member form with existing typed members
- **THEN** inspection preserves the authored origins and typed facts, and the renderer retains authored row order and visible text

### Requirement: Residual Object endpoint syntax

The PlantUML frontend SHALL resolve qualified Object endpoints and preserve direction, quoted multiplicities and endpoint decorations for the forms established by the pinned compatibility inventory.

#### Scenario: An Object relation names scoped instances

- **WHEN** an accepted Object relation uses scoped instance names and a verified directional or decorated form
- **THEN** the relation resolves to the intended instances, and rendering places labels and markers at their semantic endpoints

#### Scenario: A malformed form accompanies a valid block

- **WHEN** a source file contains a malformed Class or Object form and a valid sibling block
- **THEN** the diagnostic identifies the authored range and the valid sibling remains available for inspection and rendering

### Requirement: Render resolved member links and verified Entity generalization

The PlantUML analysis and rendering pipeline SHALL preserve qualified Object link endpoints at their visible member rows and support verified Entity-to-Entity generalization.

#### Scenario: Relationship between Object members

- **WHEN** a relationship identifies two Object members with qualified endpoints
- **THEN** the rendered link touches the resolved member rows at the authored sides where applicable, retaining the relation direction, decorations and source references

#### Scenario: Generalization between entities

- **WHEN** two entities use a verified generalization arrow
- **THEN** typed inspection exposes the inheritance and rendering places the hollow triangle at the general endpoint

#### Scenario: An endpoint has a multiplicity and decoration

- **WHEN** an Object relationship contains an authored multiplicity at a decorated endpoint
- **THEN** the multiplicity remains next to its endpoint with measurable clearance from the decoration and node boundary
