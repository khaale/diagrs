# PlantUML folded note outlines

| Source | Visible behavior |
| --- | --- |
| [Sequence notes](../../../tests/pipeline-consumer/fixtures/annotations/folded/sequence.puml) | Message, participant, group and across notes have a folded top-right corner and no attachment connectors. The two-participant note retains its authored blue fill. |
| [Structural notes](../../../tests/pipeline-consumer/fixtures/annotations/folded/structural.puml) | The standalone, container and relationship notes have a fold. The member pointer shares the authored green fill and reaches the measured row. The container keeps its independent dashed leader. |
| [Named note leaders](../../../tests/pipeline-consumer/fixtures/annotations/folded/named-leaders.puml) | The shared note has a folded body and a separate dashed leader to each component. |
| [Sequence shape controls](../../../tests/pipeline-consumer/fixtures/annotations/folded/sequence-shapes.puml) | The blue `rnote` stays rectangular. The `hnote` stays hexagonal. |
| [Clearance near the fold](../../../tests/pipeline-consumer/fixtures/annotations/folded/near-fold.puml) | The italic glyph and the top table border clear the stroked fold seam. |
| [Standalone note with a wide stroke](../../../tests/pipeline-consumer/fixtures/annotations/folded/standalone-stroke.puml) | The viewport contains the authored red note border at the right edge. |

Run these commands from the repository root with the pinned Java PlantUML
1.2026.2 JAR and Graphviz installed. View both exports at their intrinsic
dimensions to compare at the same scale.

```sh
CARGO_INCREMENTAL=0 cargo build -p diagrs-cli
fixtures=tests/pipeline-consumer/fixtures/annotations/folded
out="$(mktemp -d)"
for source in "$fixtures"/*.puml; do
  name="$(basename "$source" .puml)"
  for format in svg png; do
    java -Djava.awt.headless=true -jar /path/to/plantuml.jar -pipe -t"$format" -nometadata \
      < "$source" > "$out/$name.java.$format"
    target/debug/diagrs plantuml -pipe -t"$format" -nometadata \
      < "$source" > "$out/$name.diagrs.$format"
  done
done
```
