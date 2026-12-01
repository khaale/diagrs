## Why

The accepted M7p mixed fixture still reports a Java-valid enum as unsupported. Architecture queries also lose common classifier and member details when an abstract class uses visibility markers or a method takes arguments.

## What Changes

Extend the typed Class family and PlantUML lowering for enum classifiers and literals, abstract classes, member visibility and ordinary parameterized operation signatures. Exercise the analysis API and portable inspection against unchanged PlantUML.

## Capabilities

### New Capabilities

- `notations/plantuml/class-input` — Inspect classifier kinds, enum literals and method signatures with authored origins.

## Impact

Builds on M7m and M7p. This slice is graphics-free. Package scopes, generic type syntax, multiplicities and implicit classifiers remain separately tracked Class work.
