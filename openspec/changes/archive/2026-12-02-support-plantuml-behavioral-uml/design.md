## Context

The target covers Activity, State and Timing. Input means inspectable PlantUML syntax plus family-specific queries through an analysis-only consumer.

## Decisions

Retain the PlantUML AST and origin map at the notation boundary. Choose family-owned types for typed control flow, state transitions and time-based events. Reuse existing family contracts when their invariants fit, and register additional typed pipelines through the facade where needed. Keep shared directives in the common frontend and apply the caller's input permissions throughout.

Use the pinned Java oracle for dialect acceptance and reviewed per-block expectations for semantics. Start with the cases in the delta spec, inventory the remaining documented constructs for each type, and keep partial coverage visible in the matrix. Each case must run from unchanged source without a renderer.

## Semantic inspection

Activity control flow, state transitions and timing events belong to their families. Each family supplies its portable projection through the [inspection contract](../2026-12-02-generalize-diagram-inspection/proposal.md). PlantUML owns the source AST and lowering. Verify family facts with an independently constructed model, then run unchanged PlantUML fixtures through the same inspector. Source references retain the identity of each input.
