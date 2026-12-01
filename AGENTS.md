# OpenSpec implementation

When coordinating implementation, follow the [change order and dependencies](docs/roadmap.md#openspec-implementation-order). By default, launch each ready change in its own child BB thread with Codex `gpt-6.2-sol` and reasoning level `medium`. Use the project checkout for sequential work so each child starts with the preceding local commit.

Give the child the exact change ID and the [implementation skill](.agents/skills/implement-openspec-change/SKILL.md). The child owns implementation, delegates testing to Luna High and final review against the change and architecture to Astra High, then commits the verified change locally and reports the hash. A child already assigned a change follows the skill directly.

For changes affecting dialect compatibility, update the relevant [support matrix](docs/compatibility/README.md) with the verified scope, limitations and test evidence.
