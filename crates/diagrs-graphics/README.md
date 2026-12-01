# Shared rendering and output

A family presenter builds a view, measures its labels, and paints the placed
geometry. The scene uses logical pixels with a top-left root origin. Each
primitive can carry a view occurrence. The family view resolves it to a
model object and source origin. The presenter can reuse the same measurement
and placement when repainting a fill change.

With the facade features `structural-render`, `svg` and `png` enabled, a
caller can prepare a structural block once and export its scene to both
formats. Supply an OpenType font to the default presenter. The example uses an
existing analyzed `block` and `font_bytes`.

```rust,ignore
use diagrs::{
    graphics::{ExportOptions, Exporter, Font},
    png::Png, structural_pipeline, svg::Svg, Application, RenderOptions,
};

let font = Font::new(font_bytes).unwrap();
let mut app = Application::new();
app.register_pipeline(structural_pipeline(font.clone())).unwrap();

let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
let options = ExportOptions { scale: 1.0, fonts: &[font] };
let svg = Svg.export(&prepared.scene, &options).unwrap();
let png = Png::default().export(&prepared.scene, &options).unwrap();
```

Engine selection follows the call override, the source request, the
application family default and the library default. Engine names match
without regard to ASCII letter case. An unavailable selection
returns a located error and leaves analysis queryable. The facade performs no
implicit fallback. Use `RenderOptions::layout` for one-call spacing overrides.
Use `Prepared::view` and `Prepared::placement` for the concrete family types.
Callers can register named output adapters with `Application::register_exporter`
and select one with `Application::export`. They can also supply an `Exporter`
for one facade call or call it directly on the scene. The scene also supports ordered groups,
translations and rectangular clips.

## Fonts, scale and pixels

The text service shapes a single caller-supplied OpenType face with
Rustybuzz. It uses font advances and line metrics for measurement, preserves
explicit breaks and wraps at whitespace. A single word can exceed the
preferred wrap width. Placed text retains its line strings, relative baselines
and glyph outlines. SVG writes the outlines with a title for each line. This
keeps the glyph geometry independent of fonts installed on the viewing
machine. The default PNG adapter rasterizes that SVG with resvg. Export scale
sets the viewport and device bounds while the scene stays in logical pixels.

A different rasterizer can be passed to `Png::new`. It receives the scene,
scale and the caller's font resources. The encoder reads the declared stride,
supports RGBA8 and BGRA8, and emits straight-alpha RGBA PNG. It skips row
padding, unpremultiplies color for premultiplied input, and rejects buffers with
invalid dimensions, stride or byte count. The `diagrs-png` crate's
`svg-rasterizer` feature can be disabled when using a custom rasterizer
directly.

## Integration evidence

The [downstream render tests](../../tests/pipeline-consumer/tests/structural_render.rs)
check the winning fill and measured Cyrillic lines in SVG, and decode PNG to
check the corresponding ink bands and dimensions with the same font. They also
check clipping and paint order at 2×, premultiplied BGRA with padded rows,
an external presenter's measured label band, and the exact third-party route
point `(140, 80)` in both the scene and unit-scale SVG. The
[external-family tests](../../tests/pipeline-consumer/tests/render.rs) exercise
the production SVG exporter and located missing or incompatible engine
diagnostics through the generic facade.

```sh
cargo test --locked -p pipeline-consumer --features render
cargo tree --locked -p pipeline-consumer --no-default-features -e normal,build
```

### M4 sequence exports

The optional sequence presenter uses the same scene primitives as the
structural pipeline. The [sequence render tests](../../tests/pipeline-consumer/tests/sequence_render.rs)
match an activation bar to its originating event, verify its SVG rectangle
and decoded PNG pixels, and check a placed label in the scene, SVG transform
and corresponding PNG ink band. SVG and PNG accept scenes from the built-in
engine and a caller engine on the unchanged upstream Teoz source. The
subsequent default call produces byte-identical exports to the initial call.

```sh
cargo test --locked -p pipeline-consumer --no-default-features --features sequence-render --test sequence_render
```
