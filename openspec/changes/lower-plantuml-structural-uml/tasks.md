## 1. PlantUML parsing and lowering

- [x] 1.1 Implement Class parsing and lowering. Add a Java-checked fixture containing classes and interfaces with members, inheritance and a labeled association. Verify via public APIs that a consumer queries member ownership, relation kinds, endpoints and authored locations.
- [x] 1.2 Implement Object parsing and lowering. Add a Java-checked fixture containing objects with field values and a labeled link. Verify via public APIs that a consumer queries instance identities, values and the link without interpreting instances as classes.
- [x] 1.3 Implement Use Case parsing and lowering. Add a Java-checked fixture containing actors, use cases, a system boundary and include or extend relationships. Verify via public APIs that a consumer queries actor and use-case kinds, containment, directed relation labels and endpoints.
- [x] 1.4 Implement Deployment parsing and lowering. Add a Java-checked fixture containing nested nodes and artifacts linked across deployment boundaries. Verify via public APIs that a consumer resolves deployed artifacts, containment and the typed relation to the original declaration and connection.

## 2. Compatibility verification

- [x] 2.1 Register the frontend with the shared families and inspect a mixed-block document. Exercise unsupported valid syntax, preserving a located diagnostic and recoverable facts in the affected block.
- [x] 2.2 Verify source-linked AST access and the analysis-only dependency graph. Publish the tested scope and open gaps per type in the input matrix.
