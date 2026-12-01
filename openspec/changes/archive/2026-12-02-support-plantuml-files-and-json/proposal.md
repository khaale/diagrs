## Why

Files and JSON are small PlantUML non-UML inputs that exercise ordered containment, typed inspection and a visible result without an external renderer.

## What Changes

Support plain slash-separated paths in standalone Files blocks and JSON object or array documents in standalone JSON blocks. Produce source-linked typed models, portable v2 inspection and SVG/PNG previews. Advanced Files notes and markup, JSON highlights and styles, preprocessing JSON and the YAML frontend are beyond this slice.

## Capabilities

- `notations/plantuml/files-and-json` covers block recognition, analysis, presentation and recovery for the two inputs.

## Impact

Extends the PlantUML frontend and host registration using existing family, scene, text and export contracts. Adds fixtures and paired gallery pages.
