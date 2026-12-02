# PlantUML style cascade examples

[fixtures.puml](fixtures.puml) contains original examples for package frames,
wrapped labels, source-order overrides, named fills and Sequence branch colors.
The Python driver also creates synthetic connector inputs for the supported
families. It compares pinned Java SVG with the normal diagrs PlantUML pipe
entry point, inspects source ranges and semantic endpoints through the native
API, and checks exported PNG pixels. [remaining.py](remaining.py) exercises
package shapes, distinct head ink, styled hyperlinks, shadows and chamfers,
scoped Sequence stereotypes, annotation and Activity measurements, and canvas
transparency, partial opacity and gradients. The driver also probes Class
compartments, multiline alignment, parallel structural and Activity strokes,
rank opt-out, straight and turning Activity tracks, transparent heads, fixed port and marker geometry, and RGBA
shape fills and gradient stops. Sequence probes distinguish lifelines, delays,
activation bars, participant boxes, fragment paint and directional message
label placement. Timing probes cover grid and ruler strokes, state labels,
robust traces and concise ribbons. The contour and connector probes check
transparent strokes, independent head ink, inline restoration and note dash.
RGBA fixtures compare partial stroke opacity in SVG and PNG and test bracketed
color in six UML families. Standalone JSON and Files fixtures verify scoped
styles, font measurement, origin stability and sibling recovery.
Package tests distinguish the Component and Class selector signatures.
The Sequence fragment and State marker examples compare rounded tab corners,
fixed branch separator strokes and styled initial and final circles. Text
fixtures compare RGBA glyph and hyperlink paint, inline color restoration,
transparent contours and the hosts that measure `MinClassWidth`. Structural
heading fixtures cover the symbol title cascade, Class header wrapping and
the ELK interface label envelope with unchanged circle geometry.

Use the [digest-pinned PlantUML 1.2026.2 JAR](../plantuml-baseline/README.md),
OpenJDK 17, Graphviz and Python with Pillow.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p diagrs-cli
python3 tests/plantuml-style-cascade/check.py \
  --diagrs target/debug/diagrs \
  --jar /path/to/plantuml-1.2026.2.jar
python3 tests/plantuml-style-cascade/remaining.py \
  --diagrs target/debug/diagrs \
  --jar /path/to/plantuml-1.2026.2.jar
```

The [support matrix](../../docs/compatibility/plantuml-style-cascade.md) records
the tested syntax, the oracle's family differences and the remaining limits.
