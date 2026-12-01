# Mermaid support

Through **M1a (`7972607`)**, diagrs has no Mermaid frontend. The optional Mermaid change targets a narrow `sequenceDiagram` subset after M4. The upstream version and comparison fixtures are pending. [Change scope](../../openspec/changes/add-mermaid-sequence-frontend/proposal.md)

| Construct or case | Syntax | Analysis | Layout | SVG | PNG | Evidence and next milestone |
|---|---|---|---|---|---|---|
| `sequenceDiagram` with implicit participants and `Client->>Billing: pay` | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | The optional change specifies two participants, one directed message and an authored arrow span. |
| Explicit participants and `alt/else` branches | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | Planned paired inputs check branch order, identities and each notation's source spans. The planned render check covers SVG. |
| A supported message mixed with an unhandled event | Unsupported | Unsupported | N/A | N/A | N/A | The planned recovery check requires a partial result and a located diagnostic. |
| Other diagram families, including flowcharts, class and state diagrams | Unsupported | Unsupported | Unsupported | Unsupported | Unsupported | Outside the proposed sequence change. |

The shared sequence pipeline can provide downstream stages once Mermaid input reaches it. The optional change defines the first end-to-end assertions for that path. [Acceptance scenarios](../../openspec/changes/add-mermaid-sequence-frontend/specs/notations/mermaid/sequence-input/spec.md) · [Matrix legend](README.md#reading-the-stages)
