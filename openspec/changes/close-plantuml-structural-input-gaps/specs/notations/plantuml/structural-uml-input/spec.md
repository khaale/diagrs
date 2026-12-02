## ADDED Requirements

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
