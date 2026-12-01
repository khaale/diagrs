## Why

The shared-feature matrix records gaps in URL resources. This change tracks closure against PlantUML 1.2026.2.

## What Changes

Complete HTTP(S) include and theme handling in the native hosts and browser through explicit per-call permissions and host resolver/transport. Support existing offline snapshot callers. Keep destination/redirect decisions at the resolver boundary.

## Capabilities

- `notations/plantuml/url-resources` — Opt-in URL resources.

## Impact

After include selection settles resolver identity. Native and browser host changes can overlap style work.
