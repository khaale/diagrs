## Implementation and acceptance

- [x] 1. Verify the checkpoint accepts `-nometadata` with the exact SVG pipe command, using synthetic Unicode blocks with ordered output and no embedded source metadata.
- [x] 2. Verify batch and singleton output equivalence for supported inputs and preserve the existing pipe error and flush contracts.
- [x] 3. Replay the private corpus in place if available. Compare the historical 63 successful inputs and record aggregate successes and first blockers. Keep the gate reusable by subsequent compatibility changes.
- [x] 4. Update the CLI support matrix and run strict OpenSpec validation and CLI regressions.

Checkpoint `bd2ef2c` passed the CLI and sequence review. The [CLI matrix](../../../docs/compatibility/plantuml-cli.md#aggregate-batch-replay) records 88 successes with the exact invocation, preservation of the historical 63 successes, and ordered batch equivalence.
