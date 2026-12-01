## Why

Architecture repositories contain modeler exports with stable process IDs and authored views. A caller needs to inspect the process even when its XML contains no diagram.

## What Changes

Add optional BPMN XML analysis and a typed process family. Retain the selected subset of BPMN Diagram Interchange (DI) for a subsequent presenter.

## Capabilities

### New Capabilities

- `core/semantics/process` — Query process elements and directed sequence flows by identity.
- `notations/bpmn/xml-input` — Inspect source-linked XML and its authored diagram planes.

## Impact

Use the existing public registration and versioned inspection contracts. Ship this slice through a graphics-free Rust consumer. Rendering authored planes is the next roadmap step.
