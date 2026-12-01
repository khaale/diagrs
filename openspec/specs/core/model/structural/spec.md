# core/model/structural Specification

## Purpose
Provide queryable identities, containment and resolved relationships for structural diagrams.

## Requirements

### Requirement: Resolved component inventory

The model SHALL enumerate each resolved element once per block with its kind, identity, containment, available alias and display name, and source origin.

An element SHALL have at most one containment parent. Consumers SHALL be able to query a qualified domain role on an element while retaining its structural kind and model-local identity.

#### Scenario: Repository-specific role

- **WHEN** a frontend attaches a repository-defined role to a component
- **THEN** a catalog consumer can filter by that role and follow the same component identity to its containment parent and source.

#### Scenario: Repeated component use

- **WHEN** multiple edges use an alias for a component declared inside two packages
- **THEN** a consumer can find one component, its parent chain and a source location for catalog validation.

### Requirement: Typed relationships and endpoints

The model SHALL preserve endpoint identity, port kind and owner, and hidden directional relationships.

#### Scenario: Edge across containers

- **WHEN** a component in another package references a port by alias
- **THEN** the relationship resolves to the port and its owner and both containment paths are available.

#### Scenario: Navigate from a resolved dependency to its source

- **WHEN** a catalog consumer inspects a dependency whose endpoints were declared through aliases
- **THEN** the relationship identifies both resolved elements and the originating arrow command, and each element retains its own declaration or expansion origin.
