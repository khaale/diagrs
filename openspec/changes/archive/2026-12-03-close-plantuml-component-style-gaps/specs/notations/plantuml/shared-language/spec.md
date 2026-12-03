## ADDED Requirements

### Requirement: Verified Component presentation and Node colors

The PlantUML frontend SHALL preserve typed Component and Node inventory while applying the presentation modes and inline colors established by the pinned compatibility inventory.

#### Scenario: An accepted Component style changes the visible symbol

- **WHEN** a Component block sets `skinparam componentStyle` to `uml1`, `uml2`, or `rectangle`
- **THEN** explicit components and bracketed declarations or endpoints use the setting active when they are created and retain their identities and authored ranges
- **AND** UML1 leaves have two left tabs, UML1 containers and UML2 components have an inset badge, and rectangle components have a plain outline

#### Scenario: A Node declaration sets an inline color

- **WHEN** a Node enclosure in a Component block sets an inline fill or channel list immediately before its opening brace
- **THEN** the specified channels override their inherited values and the model and renderer retain the declaration and its children

### Requirement: Quoted description labels with parenthesized use-case aliases

The PlantUML frontend SHALL recognize a quoted description label followed by `as (Alias)` as an explicit use-case symbol in the DESCRIPTION subset.

#### Scenario: Bare links resolve to the use-case alias

- **WHEN** a DESCRIPTION block declares `"Reserve bay" as (Reserve) #Pink` and uses `Reserve` as a relationship endpoint
- **THEN** the relationship resolves to the authored use-case symbol and its visible ellipse uses the inline fill
