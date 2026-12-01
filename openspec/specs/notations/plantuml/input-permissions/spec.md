# notations/plantuml/input-permissions Specification

## Purpose
Let an application control PlantUML resource access and evaluation independently.

## Requirements

### Requirement: Caller-controlled permissions

The frontend SHALL default every resource and evaluation permission to off and SHALL enforce them on direct expansion, facade analysis and rendering that consumes source. Configuration SHALL be isolated between callers. Source text SHALL have no authority to enable a permission.

The public runtime configuration SHALL provide independent flags for local file reads, bundled library reads, URL access, macro/procedure expansion, function/expression evaluation, conditionals and loops. Granting any one SHALL leave the others unchanged. A denied operation SHALL yield a located policy diagnostic and mark the affected block incomplete. A permitted operation outside the supported language subset SHALL yield a coverage diagnostic.

#### Scenario: Disabled include on every entry point

- **WHEN** a document requests an include under default settings through a public input path
- **THEN** the resolver receives zero requests, strict analysis reports a located policy denial and recovery preserves the unaffected inventory.

#### Scenario: Independent opt-ins

- **WHEN** a caller permits local files and procedures while a nested procedure requests a URL
- **THEN** the permitted local statements expand and the URL request is denied before any fetch. A separate caller using defaults still denies both local reads and procedure expansion.

#### Scenario: Evaluation controls

- **WHEN** a permitted procedure encounters a function, conditional or loop with its corresponding permission disabled
- **THEN** the disabled operation is diagnosed without executing its body or performing any resource access from that body.

### Requirement: Bounded transitive operations

Enabled operations SHALL honor resource restrictions and finite evaluation budgets throughout each request.

#### Scenario: Nested or redirected destination

- **WHEN** a permitted resource leads to a nested or redirected destination outside the caller’s allowed resources
- **THEN** the library or supplied resolver refuses the destination before reading it and reports the requesting source.

#### Scenario: Expansion limit

- **WHEN** permitted calls exhaust a configured budget
- **THEN** evaluation terminates with a located diagnostic and an incomplete result.
