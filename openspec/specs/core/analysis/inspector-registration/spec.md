# core/analysis/inspector-registration Specification

## Purpose
Allow registered frontends and semantic families to own portable inspection projections.

## Requirements

### Requirement: Extension-owned inspection

The facade SHALL inspect any registered semantic family through a projector associated with its model type. Syntax projection SHALL be selected by the frontend. The public analysis path SHALL expose block identity, available family information, completeness, authored locations and diagnostics independently of renderer availability.

#### Scenario: Equivalent inputs

- **WHEN** two frontends produce the same family facts
- **THEN** a consumer uses one semantic inspection call and obtains equivalent facts while each syntax result and authored range belongs to its own input.

#### Scenario: External family

- **WHEN** a linked consumer adds a new family, a payload schema and an inspector
- **THEN** the facade can inspect its typed model through public registration without adding a family or notation case to the facade or installing graphics.

#### Scenario: Incomplete coverage

- **WHEN** a document contains a block without an interpretable model, or a registered model without a portable inspector
- **THEN** the result identifies which capability is missing, preserves available typed analysis and source diagnostics, and still exposes the inspectable sibling blocks.
