## Why

Applications inspect diagrams from different sources. The caller needs to choose which resources a document may read and which directives it may evaluate.

## What Changes

- Introduce default-off runtime permissions for resource access and directive evaluation.
- Apply the same policy on all frontend paths and report denials at the requesting source.

## Capabilities

### New Capabilities

- `notations/plantuml/input-permissions` — Let an application control PlantUML resource access and evaluation independently.

## Impact

Builds on component analysis. Supplies the policy for library, theme and URL expansion and for analysis initiated by rendering.
