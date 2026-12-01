# formats/svg-png-export Specification

## Purpose
Render placed diagrams to vector and raster artifacts using shared text geometry and computed styles.

## Requirements

### Requirement: Consistent export

The library SHALL export SVG and PNG from the same scene using the view's computed styles and measured line breaks.

Output adapters SHALL return artifact bytes and their media type. A caller-selected rasterizer SHALL receive the scene, requested scale and font resources. Its pixel buffer SHALL declare dimensions, stride, pixel format and alpha convention for the encoder.

#### Scenario: Styled multiline label

- **WHEN** a component with a style override and a wrapped Cyrillic label is exported to both formats
- **THEN** the override is applied and both artifacts preserve the measured line breaks.

#### Scenario: Replace the raster backend for PNG

- **WHEN** a caller supplies a raster backend for the PNG adapter
- **THEN** the encoded artifact identifies itself as PNG and its decoded pixels match the declared buffer, including row padding and the alpha convention.
