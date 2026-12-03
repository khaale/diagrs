## Why

Explicit ELK renders of nested PlantUML diagrams can grow tall and route links around container headings that the pinned Java renderer does not model as routing obstacles. Measured edge-label sizes still affect placement and readability.

## What Changes

Use common graph preparation for explicit built-in PlantUML Component ELK based on the verified Java adapter behavior. Allow compact container geometry and use ELK routes where they preserve attachment, containment and readable labels. Verify the effect on nested diagrams and on larger external examples. Preserve existing layout selection and the conventional Graphviz outputs.

A follow-up audit found that the compact profile leaves layout differences in layer ordering and automatic edge-label wrapping. Align the built-in adapter for explicit PlantUML Component ELK with the verified Java ranking and label-sizing rules. Preserve authored global orientation and relationship semantics. Use Spring Boot and Enterprise as larger comparison controls.

Use the same preparation for small and large Component graphs, with or without attached notes, so ELK can produce simpler routes itself. Limited heading clearance may be relaxed for an individual relation when a detour adds avoidable bends and the heading remains readable.
