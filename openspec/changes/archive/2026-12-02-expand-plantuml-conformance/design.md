## Context

Expand coverage incrementally against the selected Java release. A passing syntax check alone cannot establish that the declared constructs survived analysis.

Resolve the versioned standard-library include and its transitive includes through the PlantUML frontend. Evaluate the library's own definitions through the preprocessor and pass the expanded declarations, stereotypes, labels and relations to the ordinary structural parser. Derive role information from the emitted stereotypes. Preserve the authored call, definition and include chain in the origin map. Macro names are resolved through the active definitions. The same mechanism must work for user libraries. Keep the comparison harness and Java oracle in conformance tooling. Read the public block results to report observed facts even in an analysis-only build.

## Decisions

Use explicit caller permissions for bundled library lookup and the bounded evaluation operations needed by the selected C4 definitions. Exercise the same source with expansion denied and check the diagnostic at the requesting site. Relative or remote resources reached during expansion require their own permissions. [Input permission contract](../2026-12-02-configure-plantuml-input-permissions/specs/notations/plantuml/input-permissions/spec.md)

**Broaden the corpus by language construct and family.** Start with representative multi-block files, library C4 includes, style rules, failures and real project inputs. Select subsequent families from observed usage.

Use the C4 container example as the first functional target. The audit found the relationship in both candidates but could not trace expanded elements to their authored calls through the tested APIs. Measure the actual milestone 2–4 implementation before changing it. If all C4 facts already pass, retain that case and choose another Java-valid failure from the scoped corpus. Record the expected facts for that case before fixing it.

**Publish evidence for each release claim.** Report Java version, family, constructs, acceptance, semantic checks and gaps. Separate Java rejection from valid-but-unimplemented behavior.

## Risks and trade-offs

A blanket percentage can conceal a missing construct. Report evidence by feature and keep the original input and case provenance accessible.
