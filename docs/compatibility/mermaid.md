# Mermaid support

The [sequence frontend change](../../openspec/changes/archive/2026-12-02-add-mermaid-sequence-frontend/proposal.md) verifies a standalone `sequenceDiagram` subset against hand-authored expectations and paired PlantUML fixtures. The [Mermaid sequence syntax reference](https://mermaid.js.org/syntax/sequenceDiagram.html) defines the notation. The [Mermaid CLI matrix](mermaid-cli.md) records upstream 11.12.0 process and SVG evidence for the two supported fixtures.

| Construct or case | Syntax | Analysis | Scope and evidence |
|---|---|---|---|
| `sequenceDiagram` with implicit participants and `Client->>Billing: pay` | Supported | Supported | Two participants in first-use order, one directed message and the authored arrow span. [Mermaid](../../tests/mermaid-consumer/fixtures/message.mmd) · [PlantUML](../../tests/mermaid-consumer/fixtures/message.puml) |
| `participant ID` and `participant ID as Label`, with `alt`, `else` and `end` | Supported | Supported | Plain-text labels, explicit identities and ordered branch messages with source origins. `->>` and `-->>` map to solid and dashed directed messages. [Mermaid](../../tests/mermaid-consumer/fixtures/alternatives.mmd) · [PlantUML](../../tests/mermaid-consumer/fixtures/alternatives.puml) |
| Supported messages around an unsupported `opt` group | Partial | Partial | The group opener has a diagnostic and strict validation rejects the recovered result. Messages in the enclosing alternative stay in their authored branches. [Recovery fixture](../../tests/mermaid-consumer/fixtures/unsupported.mmd) |
| Other diagram families, including flowcharts, class and state diagrams | Unsupported | N/A | The frontend requires a standalone sequence header. |

The supported subset uses one statement per line, participant identifiers made of letters, digits or underscores, and plain-text labels. Other arrows, activations, stereotypes, notes, links, Markdown and HTML label styling, and Markdown containers are outside this syntax subset.

## Planned shared sequence semantics

The target is unchanged Mermaid input for constructs whose meaning the sequence family can preserve across dialects. The frontend keeps Mermaid tokens and source ranges. Compare meaning through the family API and check Mermaid acceptance against the pinned 11.12.0 engine.

| Mermaid construct | Target | What to verify |
|---|---|---|
| `opt … end` | Planned | Preserve the condition, optional fragment, enclosed events and their order. The recovery case above documents current behavior. |
| `activate`, `deactivate`, message suffixes `+` and `-` | Planned | Compare the affected participant, start and end events, and nesting depth. Exercise a nested self-call and check label clearance on export. |
| `actor`, participant groups (`box`), and `Note left of`, `right of`, `over` | Planned | Preserve participant kinds, group membership and note text, position and targets, including notes spanning two lifelines. |
| Further message arrows with a shared meaning | Planned | Check direction, line style and arrowhead for each spelling. Preserve any distinction that changes the meaning in the model. |
| Loops, parallel branches, breaks and participant creation or destruction | Planned | Extend the family where needed to retain fragment kind, branch membership, event order and participant lifetimes. A Mermaid `par/and` branch can contain several events. The existing Teoz same-row group alone cannot represent this. |

Each promoted row needs an unchanged Mermaid fixture, its upstream result, and checked family or presentation facts. Use a paired PlantUML input where the constructs are equivalent. Update the CLI matrix when a formerly unsupported fixture becomes renderable through `mmdc`. [Mermaid sequence reference](https://mermaid.js.org/syntax/sequenceDiagram.html)

The [analysis-only consumer](../../tests/mermaid-consumer/tests/analysis.rs) selects the Mermaid frontend and the sequence model projector through the core contracts. The [paired consumer](../../tests/mermaid-consumer/tests/paired.rs) registers both frontends with the facade, checks the existing sequence projector and renders the pairs through the same sequence engine and SVG exporter.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
cargo tree --locked -p mermaid-consumer --no-default-features
cargo test --locked -p mermaid-consumer --no-default-features
cargo test --locked -p mermaid-consumer --features render
```

[Acceptance scenarios](../../openspec/changes/archive/2026-12-02-add-mermaid-sequence-frontend/specs/notations/mermaid/sequence-input/spec.md) · [Matrix legend](README.md#reading-the-stages)
