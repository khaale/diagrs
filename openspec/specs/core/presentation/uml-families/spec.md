# core/presentation/uml-families Specification

## Purpose
Present Class, Object, Use Case, Deployment, State and Timing models through the shared render pipeline.

## Requirements

### Requirement: Present each typed UML model

The registered presenters SHALL render each supported family through the public scene and SVG/PNG exporters and retain source identity for authored elements.

#### Scenario: Class diagram

- **WHEN** a caller renders the supported Class input exercised by class-details and a package with a relation across its boundary
- **THEN** the images show classifier compartments, names, attributes, operation signatures, visibility, enum literals and UML relationship endings, with nested package frames around their members.

#### Scenario: Object diagram

- **WHEN** a caller renders the supported Object input exercised by m7p-object
- **THEN** the images show named instances with field values and labeled links attached to the correct instances.

#### Scenario: Use Case diagram

- **WHEN** a caller renders the supported Use Case input exercised by m7p-use-case
- **THEN** the images show actor glyphs, use-case ellipses, a system boundary, associations and directed include or extend relations carrying their stereotypes.

#### Scenario: Deployment diagram

- **WHEN** a caller renders the supported Deployment input exercised by m7p-deployment
- **THEN** the images show nested deployment nodes, artifact glyphs and labeled connections between the authored endpoints across boundaries.

#### Scenario: State diagram

- **WHEN** a caller renders the supported State input exercised by state-transitions
- **THEN** the images show composite states enclosing their children, distinct initial and final symbols and directed transitions labeled with their authored events, guards and actions.

#### Scenario: Timing diagram

- **WHEN** a caller renders the supported Timing input exercised by timing-events
- **THEN** the images show labeled robust and concise lifelines, ordered state changes on a shared time axis and messages attached to the correct lanes and timestamps.

### Requirement: Expose family rendering across hosts

The facade, native CLI, PlantUML shim and browser package SHALL expose the new render pipelines with their usual block selection and diagnostics. Analysis-only consumers SHALL retain graphics-free inspection.

#### Scenario: Mixed and recovering input

- **WHEN** a mixed document has a renderable family block and a sibling with an unsupported construct
- **THEN** the supported block renders independently and the partial sibling preserves its located diagnostics.

#### Scenario: Browser and native family availability

- **WHEN** native and packed browser consumers render the same six family fixtures
- **THEN** each returns displayable SVG and decodable PNG with the expected family content.
