# PlantUML command-line compatibility

Target executable: `plantuml`. Comparison release: Java PlantUML **1.2026.2** (`bb8550d`). Status here applies to the native Rust process interface. The [input support matrix](plantuml.md) records which diagrams and shared language features the library can analyze.

| Workflow | Initial invocation coverage | Rust status |
|---|---|---|
| Discovery | `-help`, `--help`, `-version`, `--version`; identify the Rust implementation and its comparison target | Planned |
| File rendering | One or more file operands, directory discovery and quoted recursive globs, default PNG, explicit PNG/SVG through `-tpng`, `-tsvg`, `--png`, `--svg`, `-f` and `--format`; UTF-8 input including `-charset UTF-8` | Planned |
| File output | Default naming, multiple blocks per file, relative or absolute `-o` / `--output-dir` | Planned |
| Pipe rendering | `-pipe`, `-p`, `--pipe`; valid PNG or SVG on stdout, diagnostics and error artifacts as observed for the invocation | Planned |
| Syntax protocol | `-syntax` with stdin; `-checkonly` and `--check-syntax` with file operands | Planned |
| Failure behavior | Missing files, files without diagrams, invalid syntax, mixed good and bad inputs, and explicit diagnostics for unsupported options or capabilities | Planned |
| diagrs permission extension | Repeatable `--diagrs-allow <permission>`; default-off resource and evaluation grants | Planned |

For a concrete reference, the pinned Java executable returned the following results on standalone probes. These observations are test targets for the Rust binary.

| Invocation and input | Observed Java result |
|---|---|
| `plantuml -syntax` on stdin containing a sequence with two participants | Exit 0, stdout contains `SEQUENCE` then `(2 participants)`, empty stderr |
| `plantuml -syntax` on the invalid sequence fixture | Exit 200, stdout contains `ERROR`, line `2` and the syntax diagnostic, empty stderr |
| `plantuml --check-syntax bad.puml` on the same invalid sequence | Exit 200, empty stdout, diagnostic on stderr, no image |
| `plantuml -tsvg -o out src/flow.puml` with two unnamed sequence blocks | Exit 0, creates `src/out/flow.svg` and `src/out/flow_001.svg` |
| `plantuml missing.puml` or a named file containing plain text without diagrams | Exit 50 for the missing operand, exit 100 for the diagram-free file; empty stdout and a diagnostic on stderr in both probes |

The implementation change inventories remaining upstream modes and aliases, including preprocessing, metadata, further export formats, GUI and server modes, and records the disposition of each. A release claims the specific invocation and dialect cases exercised by its acceptance tests. [Implementation change](../../openspec/changes/provide-plantuml-cli/proposal.md) · [Pinned oracle](../../tests/plantuml-baseline/README.md) · [Upstream command-line guide](https://plantuml.com/command-line)
