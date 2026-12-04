## ADDED Requirements

### Requirement: Evaluate TALA placement and fixed-position routing

The structural layout evaluation SHALL compare full TALA placement and TALA routing over ELK placement against existing structural rendering on equivalent measured views.

#### Scenario: An architecture graph is laid out with TALA

- **WHEN** the prototype applies full TALA to a measured compound structural graph with a fixed seed
- **THEN** it produces inspectable node, route and label geometry with preserved graph identity or reports the unsupported constraint explicitly

#### Scenario: TALA routes connections over ELK geometry

- **WHEN** the prototype applies TALA routing to a valid ELK placement of the measured view
- **THEN** it preserves node and container geometry and authored endpoints while producing inspectable routes and label placements or reports why the geometry cannot be preserved

#### Scenario: The two variants are assessed together

- **WHEN** the evaluation is run on nested architecture and layered control graphs
- **THEN** the comparison records visible geometry, correctness, reproducibility and layout cost alongside existing ELK and Graphviz results

#### Scenario: D2-compatible preparation and refinements are evaluated

- **WHEN** the experiment runs full TALA or fixed-position TALA routing using the richer D2 input contract
- **THEN** it applies the verified applicable D2 preparation, candidate selection and refinement behavior, reports unsupported semantics and excluded passes, and compares the output with the minimal adapter under matched conditions
- **AND** the frozen-routing variant preserves ELK node and container geometry and authored endpoint identity
