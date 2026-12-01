# PlantUML local include selection

The frontend selects from caller-granted local snapshots before evaluating PlantUML commands. The resolver receives the file path without a selector and returns its resolved identity. Nested relative paths use the selected snapshot's directory. The Rust facade, native `diagrs` command and browser use documented block selection by default. The `plantuml` shim uses the pinned Java behavior for ordinary local includes.

| Construct | Verified behavior | Java PlantUML 1.2026.2 |
|---|---|---|
| `!include file` | Expands a raw fragment, or the first complete `@startuml` body in a framed file. | Same for the probed fragments and framed files. |
| `!include file!0`, `!include file!name` | Selects a zero-based UML block or the body whose opening marker has `id=name`. Only its commands expand. Missing names and indices produce located diagnostics. The same opening syntax is accepted when the source is analyzed directly. | The pinned local-file reader omits the suffix when extracting its body. The unchanged named, numeric and missing-selector probes all expand the first body. The shim also expands the first body for ordinary local includes. The gallery compares Java with native diagrs. |
| `!include`, `!include_many`, `!include_once` | Repeated local directives expand on each request. Distinct selectors can address different bodies of the same snapshot. Recursion is detected using the resolver's identity and the selected body, including name and index aliases for that body. | All three local directives repeat in the pinned probes, including repeated `!include_once` through a path alias. |
| `!includesub file!name` | Expands matching `!startsub` / `!endsub` sections in source order. The selected body can resolve a nested include relative to its own file. Repeated calls expand again. Malformed declarations report their original snapshot range. | Selection, ordering, repetition and the verdicts for missing or malformed names agree on the probes. |
| `!startsub name`, `!endsub`, `!includesub name` | A declaration's body executes in place and the latest preceding definition can be replayed in the same diagram. A same-document replay makes no resolver request and retains both definition and replay ancestry. | The probes agree on in-place execution, repeat definitions and rejection of a forward reference. |
| Missing file, denied access and recursion | A failed selection has a block-local diagnostic. Denied local access performs zero resolver lookups. Other document blocks remain independently analyzable. | Java rejects the missing-file probe. Grants, bounded recursion and valid sibling recovery are diagrs contracts. |

The scope covers literal relative paths, UML frames and literal subpart names. URL and standard-library selectors, archive or absolute paths and dynamic selector expressions are outside this scope. Comment handling comes from the shared document scanner. The generated examples verify component labels and edges through the public analysis and export APIs. The renderer is independent of selection, with no geometry parity claim. UTF-8 byte ranges, nested include chains and valid sibling blocks are asserted by the Rust consumer tests. [PlantUML preprocessor guide](https://plantuml.com/preprocessing)

- [Named and indexed block selection, with the pinned Java divergence](examples/include-block-selectors.md)
- [Repeated named subpart and nested include, with paired previews](examples/include-subpart.md)
- [PlantUML shim process verification](../../tests/plantuml-cli/README.md)
- [Rust consumer verification](../../tests/pipeline-consumer/tests/plantuml_include_selection.rs)

Replay the digest-pinned Java verdicts and command order with the [preprocessing probe](../../tests/plantuml-baseline/include-selection.py):

```sh
uv run --no-project --script tests/plantuml-baseline/include-selection.py --jar /path/to/plantuml.jar
cargo test --locked -p pipeline-consumer --test plantuml_include_selection --test plantuml_shared
```
