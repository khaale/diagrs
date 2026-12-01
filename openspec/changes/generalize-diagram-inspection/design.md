## Dispatch and data ownership

Dispatch semantic inspection from an analyzed block using its registered family and typed model. A renderer, layout and original source text are unnecessary for enumerating model facts. Frontends independently expose optional syntax inspection. Built-in and consumer-defined families use the same registration mechanism. Preserve family-native structure, including ordered events and non-graph data, under the common document and block envelope.

## Portable contract

V1 has closed unions for built-in payloads. Keep existing v1 documents and consumers valid. Document version negotiation or a compatible extension envelope with stable family and payload schema identifiers. Validate external payloads against their declared schema, report missing projectors distinctly from missing models, and check Rust, CLI and WASM agree on built-in cases. The extension point is linked Rust code. A host advertises the families it actually ships.
