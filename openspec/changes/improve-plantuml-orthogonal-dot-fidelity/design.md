## Spacing

Capture verified PlantUML spacing as source-linked layout hints. Pass effective spacing through the structural layout contract to both DOT backends. Explicit caller options take precedence. Conventional Java converts the authored distances in points to inches for DOT. The last global declaration wins for each setting. Positive decimal integers in Java’s signed integer range become spacing hints. Zero and invalid values leave the existing DOT defaults in effect.

## Order and composition

The reported graph uses top-to-bottom orthogonal routing, authored spacing, and visible and hidden directional edges. The pinned Java DOT uses a two-step ordering rule. It groups links by unordered endpoint pair at the first authored link for that pair, then writes one-unit links before regular node declarations and the others afterward. Order within a pair follows authored insertion. An explicit lateral direction normalizes to one unit even on a longer shaft. Visibility has no effect on the ordering. Class and Object promote all parallel links to one unit if any link in the pair is one unit. Java also has special handling for links carrying notes and for predeclared cluster nodes. Diagrs keeps its existing annotation and cluster representations.

Apply the verified ordering in the shared orthogonal DOT writer using authored link tracks and measured occurrence IDs. Keep semantic endpoints, origin associations and measured label sizes. Compound loops keep their existing auxiliary projection. When an exterior label has to move away from its shaft to clear other geometry, search the same bounded neighborhood for a clear position closer to that shaft.

Compare visible routes, label clearance, and branch order at common scale. Keep explicit ports, member anchors, and group boundaries intact. Include compact, dense, and compound controls.
