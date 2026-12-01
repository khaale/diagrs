## Context

The audit used Java 1.2026.2 and 19 inputs. The ignored references directory is available for investigation on this machine. A clean checkout must have enough information to run the selected cases.

## Decisions

**Pin a Java oracle and its invocation.** Begin with the version in the audit as the candidate. Record the selected release, artifact identity and acquisition instructions when establishing the baseline.

**Pair original input files with reviewed expectations.** Keep relative include paths. Use JSON Schema for case structure and per-block assertions for facts. Derive assertions from upstream tests or manual review before comparing Rust output.

Exercise the semantic comparator independently of frontend selection. For `A -[hidden]right-> B`, keep the source and expected facts fixed. The negative control changes one observed fact in a checked-in sample result. This checks that the harness can fail on lost meaning even before the Rust library exists.

**Record a parser reuse decision.** Compare the candidate APIs on nested groups, hidden edges, error recovery and expansion origins. Record what can be reused and what needs an adapter or project-owned implementation.

## Risks and trade-offs

Several Rust fixtures originated in the Java suite. Record provenance to avoid counting the same example as independent evidence.
