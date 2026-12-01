## Why

Component, Sequence and Activity already produce images. Consumers can inspect six more UML families but cannot render their typed models. A class diagram with a package and a use-case diagram with an actor should work through the same public commands as a component diagram.

## What Changes

Add render pipelines for Class, Object, Use Case, Deployment, State and Timing. Carry nested class packages from PlantUML into the Class model. Publish paired examples for all six. This completes family coverage for the nine targeted UML diagram types while individual syntax claims continue to follow the input matrix.

## Capabilities

### New Capabilities

- `core/presentation/uml-families` — Typed UML family rendering across the native and browser hosts.
- `notations/plantuml/class-packages` — Source-linked containment for classifiers in packages.

## Impact

Extends the existing M7 and M8 models and host registrations. Reuses shared text measurement, scene and exporters. The existing Component, Sequence and Activity pipelines provide regression coverage.
