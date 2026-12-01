## Why

Existing Mermaid CLI scripts provide a second concrete use for independent compatibility executables once Mermaid sequence support lands.

## What Changes

Add an optional `mmdc` executable for verified Mermaid CLI workflows, starting with file-to-SVG rendering of the supported sequence subset.

## Capabilities

- `applications/mermaid-cli`

## Impact

Depends on add-mermaid-sequence-frontend and the shared sequence pipeline. Installation is independent of the native diagrs command and PlantUML shim.
