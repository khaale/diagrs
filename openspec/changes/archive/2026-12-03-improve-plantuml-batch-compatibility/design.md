## Baseline and replay

Use PlantUML 1.2026.2 in sandbox mode as the oracle. The private baseline contains 305 distinct inputs. The exact SVG pipe invocation succeeds on zero because the flag parser rejects `-nometadata`. Without it, 63 succeed individually and also produce the same ordered output in batches of 32 and 31. First blockers are useful for prioritization. Recompute them after each capability change because fixtures can contain multiple gaps.

Use independently authored public inputs for committed regressions. Run any private replay in place with a candidate release binary and write candidate outputs outside the checkout. Compare the historical 63 successful inputs using zero status, one valid SVG per input, and per-candidate equality between batch and singleton output. Report aggregate coverage and remaining blocker types. Keep private diagrams, SVGs, diagnostic excerpts, names, paths and hashes outside repository files and public reports.

Keep metadata suppression in the CLI adapter. Maintain per-block flush behavior, error reporting and SVG byte ordering. Mixed YAML framing belongs to the YAML change. Frontend and presentation acceptance belongs to the corresponding changes in the roadmap.
