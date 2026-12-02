## ADDED Requirements

### Requirement: State declaration with alias first

The frontend SHALL accept the verified State form with an identifier followed by `as` and a quoted display name.

#### Scenario: Transition to a state declared with its alias first

- **WHEN** a diagram declares `state A as "Start here"` and transitions to `A`
- **THEN** the transition resolves to the authored state and its display name is `Start here`
