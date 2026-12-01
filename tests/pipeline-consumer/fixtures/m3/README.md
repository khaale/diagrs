# M3 structural rendering fixtures

- `compound.puml` has competing component fills, a font-size rule, a
  Cyrillic label, two levels of packages and a labeled port-to-port
  relation. The Java PlantUML 1.2026.2 SVG uses the winning fill `#DDFFDD`,
  the retained font size `19` and two Cyrillic title lines. The Rust tests
  compare computed properties and invariants using a fixed font.
- `extension.puml` has a component the consumer filters out, a nested
  component with an extra label band, and a relation that crosses both
  containers. It drives the default and third-party engines.
- `font/GolosText.ttf` is the unmodified Golos Text fixture font from
  [Google Fonts at revision 2441095](https://github.com/google/fonts/tree/2441095a0a400b0e55902565efb75344ffe8cfca/ofl/golostext).
  It is distributed under the [SIL Open Font License](font/OFL.txt).

Reproduce the Java observation using the [pinned artifact](../../../plantuml-baseline/README.md):

```sh
java -Djava.awt.headless=true -jar /path/to/plantuml-1.2026.2.jar \
  -charset UTF-8 -tsvg -pipe < tests/pipeline-consumer/fixtures/m3/compound.puml
```

For engine and export results, see the [ELK evaluation](../../../../crates/layouts/elk/README.md)
and [shared rendering evidence](../../../../crates/diagrs-graphics/README.md).
