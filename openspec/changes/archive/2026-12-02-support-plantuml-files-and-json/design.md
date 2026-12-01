## Representations

The frontend retains the block dialect and authored path or JSON token ranges. The file tree exposes ordered directory and file entries with model-local identity, parentage and source origins, including the path segment introducing each derived directory. The structured-data model exposes ordered object members, indexed array items and typed scalar values. Keep key and value spans independently addressable. Preserve number tokens without lossy conversion. These family models remain available in graphics-free builds. Future YAML lowering may reuse structured data.

## Presentation

Present path rows with visible file/directory distinctions and indentation. Show JSON field/value rows, array order and visual connections to nested containers. Use the existing text measurement and exporters. Scene selection resolves through model-local entry, value or member identity to the authored origin. The outline layout consumes measured rows and returns geometry keyed by occurrence. Keep projection v1 compatible.

## Evidence

The oracle is Java PlantUML 1.2026.2 (build bb8550d) with the pinned JAR
digest in the [gallery manifest](../../../../docs/compatibility/examples/upstream-previews.json).
Java syntax mode reports `FILES (Files)` for the path blocks and `OTHER (Json)`
for all three JSON blocks, including the malformed one. The JSON SVG supplies
the distinction. The malformed input renders an error card and the sibling
Files block renders normally. Compare each preview independently at native
scale. [Files syntax](https://plantuml.com/files-diagram) · [JSON syntax](https://plantuml.com/json)

| Fixture | Independent semantic expectations |
|---|---|
| [Interleaved Files](../../../../tests/plantuml-files-json/interleaved.puml) | Roots are A, B and overview.txt. A contains same.txt, readme.md and nested in that order. B has its own same.txt. The first path introduces A, and the derived nested directory starts at its own segment. |
| [Nested JSON](../../../../tests/plantuml-files-json/nested.puml) | Root keys are café, items and count. The quoted clé key and escaped string token have distinct UTF-8 ranges. The items list contains booleans, null, the exact number `-1.2300e+42`, the string `"null"`, an empty object and an empty array in order. Count is `9007199254740993` without rounding. |
| [Root array](../../../../tests/plantuml-files-json/array.puml) | Index 0 is null, index 1 is an object containing two occurrences of the same key with the numbers 1 and 2, and index 2 is an ordered array of two strings. Both keys have separate origins. |
| [Mixed recovery](../../../../tests/plantuml-files-json/recovery.puml) | The closing bracket following the trailing comma is the located syntax error. Its block has no model. Block 2 contains recovered/next.txt and renders on its own. |

Slash-prefixed Files lines declare literal paths, with a trailing slash
indicating a directory. JSON is parsed as a strict document whose root is an
object or array. The parser bounds nesting at 128 value levels. Both dialects
consume the authored body directly and report their kind in the authored
document scanner. Portable model v2 stores ordered inventories, with references
by model-local ID. V1 retains its existing block shape and emits null data
for these families. The Files and JSON presenters share an outline layout.

## Future YAML frontend

Use an existing Rust YAML parser for a future `@startyaml` adapter. Evaluate [saphyr-parser](https://docs.rs/saphyr-parser/latest/saphyr_parser/) first because its event API exposes source spans. Before selecting a dependency, verify UTF-8 byte ranges for keys and values inside a PlantUML block, multiline scalars, anchors and aliases, and a WASM build. Compare the supported subset with pinned Java PlantUML. The public model stays owned by diagrs. This decision adds no YAML runtime dependency to the Files and JSON slice.
