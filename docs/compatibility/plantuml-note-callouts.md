# PlantUML Class and Object note callouts

Java PlantUML 1.2026.2 paints a single attached Class or Object note as a folded outline with a tapered extension. A Class member note points to the specified row. The same renderer places a folded `note on link` beside the relationship and uses independent dashed connectors for a named note with two targets. [Pinned oracle](../../tests/plantuml-baseline/README.md)

diagrs uses one outline for the folded body and pointer, so the outline, fill and opacity extend continuously to the measured tip. The target stays on the classifier or instance boundary, or at the boundary of the specified member row. The presenter can shift the note along its authored side to clear other bodies, labels and callouts. Repeated notes on the same side of one target stack in source order. diagrs draws a pointer to each of those attachments. In the pinned probe, Java paints a pointer for the last of three direct notes on one side of the same Class. Connectors can cross in tightly packed layouts. Relationship notes keep the existing independent indication at the measured relationship label or route, and multi-target named notes keep separate dashed leaders.

## Class

The source includes two notes on the same side of one Class card, a member note on a method row, a bottom note, a note on a labelled relationship and a shared named note. [Class source](../../tests/pipeline-consumer/fixtures/annotations/callouts/class.puml)

| Java PlantUML 1.2026.2 | diagrs with Graphviz |
| --- | --- |
| ![Java Class callouts](assets/plantuml-note-callouts/class-java.png) | ![diagrs Class callouts](assets/plantuml-note-callouts/class-diagrs.png) |

## Object

The top note points to the first instance. Opposing left and right notes point to the second. The authored green and pink fills extend into their respective pointers. [Object source](../../tests/pipeline-consumer/fixtures/annotations/callouts/object.puml)

| Java PlantUML 1.2026.2 | diagrs with Graphviz |
| --- | --- |
| ![Java Object callouts](assets/plantuml-note-callouts/object-java.png) | ![diagrs Object callouts](assets/plantuml-note-callouts/object-diagrs.png) |

## Reproduce

Run these commands from the repository root with the pinned JAR, Java and Graphviz installed. Use `object.puml` for the second pair. The diagrs command also accepts `--layout graphviz-rust` and `--layout elk`. Use `-tsvg` and `--format svg` for SVG output.

```sh
fixture=tests/pipeline-consumer/fixtures/annotations/callouts/class.puml
java -Djava.awt.headless=true -jar /path/to/plantuml.jar -pipe -tpng -nometadata < "$fixture" > /tmp/java-callouts.png
CARGO_INCREMENTAL=0 cargo run -p diagrs-cli -- render --notation plantuml --layout graphviz --format png "$fixture" -o /tmp/diagrs-callouts.png
```

The acceptance checks cover the filled outline, native PNG pointer pixels, a measured member attachment, an independent relationship note, the two dashed leaders and scene bounds. The backends can differ in graph layout, note spacing, font metrics and connector paths. [Consumer tests](../../tests/pipeline-consumer/tests/plantuml_classic_layout.rs)
