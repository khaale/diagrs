## Representations

The frontend retains the block dialect and authored path or JSON token ranges. The file tree exposes ordered directory and file entries with model-local identity, parentage and source origins, including the path segment introducing each derived directory. The structured-data model exposes ordered object members, indexed array items and typed scalar values. Keep key and value spans independently addressable. Preserve number tokens without lossy conversion. These family models remain available in graphics-free builds. Future YAML lowering may reuse structured data.

## Presentation

Present path rows with visible file/directory distinctions and indentation. Show JSON field/value rows, array order and visual connections to nested containers. Use the existing text measurement and exporters. Preserve element origins through scene selection and keep projection v1 compatible.

## Evidence

Pin verdicts and native-scale references to PlantUML 1.2026.2. Include an interleaved path fixture, a Unicode nested JSON fixture with all scalar types and empty collections, a root array and malformed input followed by a valid sibling. Compare inspection as well as both image formats. [Files syntax](https://plantuml.com/files-diagram) · [JSON syntax](https://plantuml.com/json)

## Future YAML frontend

Use an existing Rust YAML parser for a future `@startyaml` adapter. Evaluate [saphyr-parser](https://docs.rs/saphyr-parser/latest/saphyr_parser/) first because its event API exposes source spans. Before selecting a dependency, verify UTF-8 byte ranges for keys and values inside a PlantUML block, multiline scalars, anchors and aliases, and a WASM build. Compare the supported subset with pinned Java PlantUML. The public model stays owned by diagrs. This decision adds no YAML runtime dependency to the Files and JSON slice.
