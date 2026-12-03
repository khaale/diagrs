## Implementation and acceptance

- [x] 1. Confirm authored spacing, option precedence, and DOT edge ordering with pinned Java. Reduce the reported layered case to a public synthetic fixture, including hidden directional edges.
- [x] 2. Carry verified spacing to both DOT backends. Qualify changes to ordering or ranking against the reported layout and independent controls. Verify the left and right branches, convergence, authored directions and labels.
- [x] 3. Compare pinned Java, starting diagrs and resulting diagrs at common scale in SVG and PNG. Verify native and bundled Rust DOT, three-profile corpus replay and ordered batch/singleton parity. Record findings in the compatibility matrix, pass strict validation, Luna High verification and Sol High review, and commit the scoped change.
