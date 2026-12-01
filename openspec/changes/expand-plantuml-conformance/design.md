## Context

Expand coverage incrementally against the selected Java release. A passing syntax check alone cannot establish that the declared constructs survived analysis.

## Decisions

**Broaden the corpus by language construct and family.** Start with representative multi-block files, library C4 includes, style rules, failures and real project inputs. Select subsequent families from observed usage.

**Publish evidence for each release claim.** Report Java version, family, constructs, acceptance, semantic checks and gaps. Separate Java rejection from valid-but-unimplemented behavior.

## Risks and trade-offs

A blanket percentage can conceal a missing construct. Report evidence by feature and keep the original input and case provenance accessible.
