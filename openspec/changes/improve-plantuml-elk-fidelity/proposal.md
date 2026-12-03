## Why

Explicit ELK renders of nested PlantUML diagrams can grow tall and route links around container headings that the pinned Java renderer does not model as routing obstacles. Measured edge-label sizes still affect placement and readability.

## What Changes

Qualify a PlantUML ELK layout profile based on the verified Java adapter behavior. Allow compact container geometry and use ELK routes where they preserve attachment, containment and readable labels. Verify the effect on nested diagrams and on larger external examples. Preserve existing layout selection and the conventional Graphviz outputs.
