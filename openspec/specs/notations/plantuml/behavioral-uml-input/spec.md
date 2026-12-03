# notations/plantuml/behavioral-uml-input Specification

## Purpose
Expose Activity, State and Timing diagrams for programmatic analysis.

## Requirements

### Requirement: Activity input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Activity diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Activity fixture

- **WHEN** an analysis-only consumer opens unchanged input containing branches and joins in current activity syntax and equivalent supported control flow in the legacy syntax
- **THEN** a consumer can traverse activities, guards, branch targets and joins with source spans for both syntax forms.

### Requirement: State input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for State diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged State fixture

- **WHEN** an analysis-only consumer opens unchanged input containing nested states and a transition with an event, guard and action
- **THEN** a consumer queries state containment and the ordered transition facts with both resolved endpoints.

### Requirement: Timing input and queries

The PlantUML frontend SHALL expose a source-linked AST and typed analysis for Timing diagrams with per-block diagnostics and completeness.

#### Scenario: Query an unchanged Timing fixture

- **WHEN** an analysis-only consumer opens unchanged input containing two lifelines with named states, explicit times, state changes and a message
- **THEN** a consumer queries ordered changes by lifeline, the times and the communication endpoints with their source spans.

### Requirement: State declaration with alias first

The frontend SHALL accept the verified State form with an identifier followed by `as` and a quoted display name.

#### Scenario: Transition to a state declared with its alias first

- **WHEN** a diagram declares `state A as "Start here"` and transitions to `A`
- **THEN** the transition resolves to the authored state and its display name is `Start here`

### Requirement: Residual State descriptions, direction and visibility

The PlantUML frontend SHALL attach `StateId : description` rows to the resolved State in the current scope in authored order. It SHALL retain each row's text, including subsequent colons, and authored origin separately from the State's identity and title. It SHALL retain explicit transition direction alongside the resolved endpoints and label facts. The State renderer SHALL display description rows and submit authored transition direction to layout as a placement preference.

The State renderer SHALL show an empty lower compartment and divider for explicit and implicit simple states by default. It SHALL apply the last `hide empty description` or `show empty description` command within the State block to those empty compartments. States, transitions and populated descriptions SHALL remain visible unless a separate directive hides them. Composite states SHALL retain their header separator and nested state area under either setting. The presenter SHALL measure the compartment before layout for both conventional Graphviz and authored ELK.

#### Scenario: An accepted State diagram combines descriptions and directions

- **WHEN** a State block uses `S : intake: check seal` followed by another description row for `S` and an isolated transition `S -L-> T`
- **THEN** the rows render in order under the resolved State title, the transition remains directed from `S` to `T` and `T` is placed to the left

#### Scenario: A visibility command is scoped to State

- **WHEN** a State block uses `hide empty description` beside a valid sibling block
- **THEN** the empty compartment is hidden, the State title and transition remain visible and the sibling remains independently inspectable and renderable

#### Scenario: An empty State compartment is visible by default

- **WHEN** a State block has implicit and explicit simple states with no description and requests conventional layout or ELK
- **THEN** each empty simple state has a measured lower band and divider, matching explicit `show empty description`. Populated descriptions and composite headers retain their own visible content
