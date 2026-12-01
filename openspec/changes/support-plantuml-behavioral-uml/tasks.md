## 1. Family analysis

- [ ] 1.1 Implement Activity parsing and lowering. Add a Java-checked fixture containing branches and joins in current activity syntax and equivalent supported control flow in the legacy syntax. Verify via public APIs that a consumer can traverse activities, guards, branch targets and joins with source spans for both syntax forms.
- [ ] 1.2 Implement State parsing and lowering. Add a Java-checked fixture containing nested states and a transition with an event, guard and action. Verify via public APIs that a consumer queries state containment and the ordered transition facts with both resolved endpoints.
- [ ] 1.3 Implement Timing parsing and lowering. Add a Java-checked fixture containing two lifelines with named states, explicit times, state changes and a message. Verify via public APIs that a consumer queries ordered changes by lifeline, the times and the communication endpoints with their source spans.

## 2. Compatibility verification

- [ ] 2.1 Register the family pipelines and query a mixed-block document. Exercise unsupported valid syntax, preserving a located diagnostic and recoverable facts in the affected block.
- [ ] 2.2 Verify source-linked AST access and the analysis-only dependency graph. Publish the tested scope and open gaps per type in the input matrix.
- [ ] 2.3 Exercise family-owned inspectors on independently constructed or consumer-notation models. Compare family facts with the PlantUML cases, including branch order, transition endpoints and timed events.
