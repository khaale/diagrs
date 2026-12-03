## Why

The standard SVG pipe invocation fails before reading stdin because the PlantUML shim rejects `-nometadata`. With that flag omitted, 63 of 305 distinct inputs in the local baseline render successfully.

## What Changes

- Accept `-nometadata` and verify valid SVG framing, order and absence of embedded source metadata.
- Establish a repeatable local batch acceptance gate for compatibility changes with an original synthetic test suite and optional private replay.
- Direct language and rendering gaps to the owning changes in the compatibility implementation order.

## Capabilities

- `applications/plantuml-cli` — metadata-free SVG pipe compatibility.

## Impact

Review and reuse the CLI part of the existing implementation checkpoint. This change can close once the CLI contract and baseline gate are verified. Later changes reuse the gate and update their own support matrices.
