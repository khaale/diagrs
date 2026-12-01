# core/model/structural-uml Specification

## Purpose
Expose typed Class, Object, Use Case and Deployment models independently of source notation.

## Requirements

### Requirement: Inspect structural UML models independently of source syntax

The structural family SHALL expose source-linked model construction, typed queries and portable inspection for Class, Object, Use Case and Deployment semantics. Any registered frontend MAY lower its supported syntax into these models.

#### Scenario: Class and object inventory

- **WHEN** an external consumer supplies models with classes, interfaces, owned members, inheritance, associations, object instances and field values
- **THEN** analysis identifies the classifiers, member owners, instances, values and typed relations with resolved endpoints and authored origins.

#### Scenario: Use case and deployment inventory

- **WHEN** an external consumer supplies actors, use cases in a boundary, deployed artifacts and connections crossing nested nodes
- **THEN** analysis returns containment, element kinds, directed include or extend relations and resolved deployment links through the public family API.
