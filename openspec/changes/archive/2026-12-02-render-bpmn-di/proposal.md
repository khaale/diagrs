## Why

BPMN modelers store a process and one or more diagrams in a single XML document. A reader should see the authored diagram and follow its visible elements back to the process.

## What Changes

Render the process subset from analyze-bpmn-xml using the selected BPMN DI plane. Reuse the shared scene and SVG/PNG exporters. Publish a visual comparison against a pinned bpmn-js viewer.

## Capabilities

### New Capabilities

- `core/presentation/process` — Present process occurrences using authored geometry.

## Impact

Depends on analyze-bpmn-xml. A graphics-free process consumer remains independently usable. Automatic layout for documents without DI is a later scope.
