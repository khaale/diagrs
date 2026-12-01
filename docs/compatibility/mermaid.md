# Mermaid support

Through **M1a (`7972607`)**, diagrs has no Mermaid frontend. The optional Mermaid change targets a narrow `sequenceDiagram` subset after M4. The upstream version and comparison fixtures are pending. [Change scope](../../openspec/changes/add-mermaid-sequence-frontend/proposal.md)

| Construct or case | Syntax | Analysis Evidence and next milestone |
|---|---|---|---|
| `sequenceDiagram` with implicit participants and `Client->>Billing: pay` | Unsupported | Unsupported | The optional change specifies two participants, one directed message and an authored arrow span. |
| Explicit participants and `alt/else` branches | Unsupported | Unsupported | Planned paired inputs check branch order, identities and each notation's source spans. |
| A supported message mixed with an unhandled event | Unsupported | Unsupported | The planned recovery check requires a partial result and a located diagnostic. |
| Other diagram families, including flowcharts, class and state diagrams | Unsupported | Unsupported | Outside the proposed sequence change. |

[Acceptance scenarios](../../openspec/changes/add-mermaid-sequence-frontend/specs/notations/mermaid/sequence-input/spec.md) · [Matrix legend](README.md#reading-the-stages)
