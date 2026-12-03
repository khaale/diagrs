## ADDED Requirements

### Requirement: State declaration with alias first

The frontend SHALL accept the verified State form with an identifier followed by `as` and a quoted display name.

#### Scenario: Transition to a state declared with its alias first

- **WHEN** a diagram declares `state A as "Start here"` and transitions to `A`
- **THEN** the transition resolves to the authored state and its display name is `Start here`

### Requirement: Residual State descriptions, direction and visibility

The PlantUML frontend SHALL attach `StateId : description` rows to the resolved State in the current scope in authored order. It SHALL retain each row's text, including subsequent colons, and authored origin separately from the State's identity and title. It SHALL retain explicit transition direction alongside the resolved endpoints and label facts. The State renderer SHALL display description rows and submit authored transition direction to layout as a placement preference.

The State renderer SHALL apply the last `hide empty description` or `show empty description` command within the State block to the empty compartments of its simple states. States, transitions and populated descriptions SHALL remain visible unless a separate directive hides them.

#### Scenario: An accepted State diagram combines descriptions and directions

- **WHEN** a State block uses `S : intake: check seal` followed by another description row for `S` and an isolated transition `S -L-> T`
- **THEN** the rows render in order under the resolved State title, the transition remains directed from `S` to `T` and `T` is placed to the left

#### Scenario: A visibility command is scoped to State

- **WHEN** a State block uses `hide empty description` beside a valid sibling block
- **THEN** the empty compartment is hidden, the State title and transition remain visible and the sibling remains independently inspectable and renderable
