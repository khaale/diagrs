## ADDED Requirements

### Requirement: Class and ER declaration and relationship forms

The frontend SHALL preserve the verified Class member types, colored spot stereotypes, composition and multiplicities. It SHALL recognize entity bodies and the verified crow's-foot relations in structural diagrams while retaining sequence entity participants in sequence context.

#### Scenario: Distinct structural and sequence entities

- **WHEN** an input includes an entity relationship diagram and a separate sequence with an entity participant
- **THEN** the first diagram retains its fields, relationship endpoints and cardinality markers, and the second retains its sequence participant and messages
