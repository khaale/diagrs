# PlantUML command-line compatibility

The `diagrs plantuml` mode implements the command. Release archives include
a sibling `plantuml` launcher for callers using that command on PATH.
The process comparison targets Java PlantUML **1.2026.2** (`bb8550d`).
Use [installation and archive instructions](../../crates/apps/plantuml-cli/README.md)
to select the executable. Diagram and preprocessing coverage follows the
[PlantUML input matrix](plantuml.md).

## Invocation coverage

The [external-process suite](../../tests/plantuml-cli/README.md) runs the same
PATH-based caller against the digest-pinned Java JAR and release-built shim.
It compares statuses, streams, artifact paths, image counts and contents.
SVG geometry and exact PNG pixels may differ. The shim uses its own font,
layout, error-image styling, help and version text.

| Workflow | Supported spellings and verified behavior |
|---|---|
| Discovery | `-h`, `-?`, `-help`, `--help`, `-h:more`, `-help:more`, `--help-more`, `-version`, `--version`. Help lists the implemented interface. Version names diagrs and the target Java release. |
| File rendering | One or more paths, immediate directory discovery and quoted recursive globs such as `src/**/*.puml`. Directory discovery filters the same extensions as Java: `apt`, `c`, `cpp`, `h`, `hh`, `hpp`, `htm`, `html`, `java`, `pu`, `puml`, `tex`, `txt`. Explicit file and glob operands do not use that extension filter. |
| Format and charset | PNG default, `-tpng`/`-png`/`--png`, `-tsvg`/`-svg`/`--svg`, `-f`/`--format png\|svg`. The last format wins. The input charset is UTF-8, also selectable with `-charset` or `--charset`. Options with a value use a separate argument. |
| File paths | Default basename and three-digit numbering from `_001` for subsequent unnamed blocks. `-o`/`-odir`/`-output`/`--output-dir` resolve relative paths from each input file's directory. Absolute paths are used as supplied. `@startuml` can name a file below the output directory, including names with spaces. Use `--ignore-startuml-filename` to always derive names from the input. |
| Stdin rendering | `-p`, `-pipe`, `--pipe`. Stdout carries only PNG/SVG bytes. Multiple images are concatenated in source order and emitted before stdin closes. Syntax error records go to stderr, with an image on stdout and exit 200. This mode takes precedence over file operands and file checking. |
| Metadata suppression | `-nometadata` is accepted. The exact invocation `diagrs plantuml -pipe -tsvg -charset UTF-8 -nometadata` writes metadata-free SVGs in source order. The process tests use independent Unicode blocks and verify that a failed block leaves valid siblings in order. [Process regressions](../../crates/apps/diagrs-cli/tests/compatibility_modes.rs) |
| Stdin syntax | `-syntax`. Stdout emits a record per block as soon as its closing delimiter is read. Sequence and component records include participant or entity counts. Errors emit `ERROR`, a zero-based line relative to the opening delimiter, and the syntax message on stdout, with exit 200. This mode takes precedence over pipe rendering. |
| File syntax | `-checkonly`, `--check-syntax`, `--syntax-check`. Exit 200 and a summary on stderr for syntax errors. No output image. |
| Render failures | A supported file batch continues after invalid syntax and writes error images. It reports the first erroneous one-based source line per file and the batch error summary on stderr, with exit 200. `-noerror`/`--no-error-image` suppresses file error images. |
| Empty or missing input | Missing named operands or unmatched globs alone exit 50. A batch ignores them when other files are found. Diagram-free file batches exit 100, with file warnings in render mode and a summary on stderr. Blank stdin exits 50 with both streams empty. |
| Permissions | `--diagrs-allow <permission>`, repeated once per grant. All seven public grants are independent and off by default. See the [policy differences](#source-policy). |

The shim processes inputs serially, so diagnostic ordering can differ from
Java's parallel file batches. Unsupported options, charsets and formats
produce a diagnostic and an unsuccessful status. Upstream Java can ignore
unknown switches or fall back to PNG for unknown format operands. The shim
reports unimplemented frontend features or missing render capabilities as
failures. Mixed files and stdin streams can still produce artifacts for their
supported blocks. Foreign delimiters inside PlantUML block comments follow
the frontend's comment boundaries. Java's specialized semantic error records, such as a port
declared outside an element, remain outside the verified syntax protocol.
These cases produce a located Rust diagnostic. Standalone invocation with no operands reports no input instead of
launching a GUI. File and pipe rendering use the public Rust pipelines for
Component, Sequence, Activity, Class, Object, Use Case, Deployment, State and
Timing. The [paired UML fixtures](plantuml.md#uml-diagrams) exercise the
supported subsets in SVG and PNG. The M7p standalone fixtures also verify
stdin syntax types and entity counts for Class, Object, Use Case and
Deployment. Deployment counts exclude nodes that contain other declarations.
Files, JSON and YAML use their own closing markers in file and stdin modes
and render in both formats. Valid blocks report `FILES (Files)`,
`OTHER (Json)` or `OTHER (Yaml)` in syntax mode. The shim reports malformed
data with a located syntax-error record and exit 200 while valid siblings
retain their output. Java's syntax mode can classify malformed data by
dialect while its renderer returns an error card. The [mixed pipe fixture](../../tests/plantuml-yaml/mixed.puml)
and [shim comparison](../../tests/plantuml-cli/check.py) verify sequence,
YAML and JSON in source order.
An empty node group counts as an entity in the shim and as a group in Java.

## Aggregate batch replay

The `improve-plantuml-batch-compatibility` CLI and sequence checkpoint was replayed against 305 private inputs with the exact SVG pipe invocation. The historical shim rejected the metadata flag before reading stdin. It rendered 63 inputs with the flag omitted. The fast compatibility fixes rendered 80 inputs with the flag, and the checkpoint rendered 88 with it. All 63 historical successes still rendered. The 88 successful SVGs matched singleton output byte for byte in ordered batches of 32, 32 and 24. The historical cohort separately matched in batches of 32 and 31.

The first analysis diagnostic on each failed input was grouped by the affected feature or family. Remaining groups include other Sequence syntax or resolution (114), other Structural (22) and Class (19) syntax or resolution, legacy definitions and grants (13), YAML (13), notes (10), State (5), arrows or lifetimes (3), Mindmap (2), and color and Activity (1 each). Fourteen cases had other input or resolution diagnostics. A case may have further blockers after its first diagnostic. The [public sequence fixture](../../tests/pipeline-consumer/fixtures/compatibility/sequence-batch.puml) was independently authored and checked with the pinned Java oracle.

The sequence syntax change rendered 134 of 305 inputs with the same
metadata-free pipe invocation. It retained all 88 checkpoint successes and
all 63 historical successes, with 46 additional inputs. The 134 SVGs matched
singleton output byte for byte in ordered batches of 32, 32, 32, 32 and 6.
The historical cohort separately matched in batches of 32 and 31.

## Source policy

Named inputs and output directories are caller-authorized paths. Document
effects use the library's default-off grants and expansion limits. Passing
a PlantUML flag such as `--svg`, `--pipe` or `-o` changes the process
workflow alone.

- `local_files` allows relative includes anchored to the including file.
  The resolver restricts canonical destinations to the top-level input's
  parent directory, or the working directory for stdin. Authorized local
  includes can nest under the same root. Absolute, escaped and nonregular
  includes are refused.
- `bundled_libraries` gives access to the three versioned C4 resources
  and the bundled Toy theme. The C4 fixture requires separate grants for
  procedure expansion, expressions, conditionals and loops.
- `macros_and_procedures` and `functions_and_expressions` enable the
  supported bounded TIM subset. Scalar assignments, interpolation and
  supported built-ins such as `%strlen` are available with the expression
  grant. Other built-ins such as `%version()` produce a located coverage
  diagnostic. See the [TIM inventory](plantuml.md#bounded-tim-inventory).
- `conditionals` and `loops` independently authorize bounded `!if` branches
  and `!while` loops. Their scalar predicates also require
  `functions_and_expressions`. The process suite checks each grant alone
  as well as successful branch selection and loop expansion with both grants.
- `urls` authorizes the frontend to ask its host resolver for a remote
  include or theme. The shim's resolver refuses all URL destinations.
  For a URL nested in an allowed local include, the diagnostic identifies
  the missing URL grant or the resolver refusal at the requesting file
  and line. Both cases make zero network requests.

The scalar, conditional and bounded-loop cases produced matching syntax
counts and SVG labels when run against the pinned Java executable.
The grant combinations are specific to the shim.

The pinned Java release can resolve the baseline's local include without
a per-effect CLI grant. The shim requires explicit opt-in and reports a
policy or capability failure on stderr. A rejected block produces no image.

For granted local includes, the shim matches the pinned Java first-block
behavior for numeric, named and missing selectors. Named subparts still select
the requested part. The native `diagrs` command honors documented block
selectors. An empty selected first body uses the shim's empty-diagram result.
The pinned Java stdin syntax probe reports a fatal parser error on that input.
[Include selection evidence](plantuml-include-selection.md)

The Rust resolver and grants apply in file rendering, file checking, pipe
rendering and stdin syntax. Diagnostics name the requesting source and
line where the snapshot is available. The shim also refuses document-supplied
output names that would traverse outside the chosen directory. Derived
outputs and document-supplied names both refuse existing symlinks within it
and preserve files selected as inputs. Completed artifacts replace their
directory entries, so a hard link to an input keeps the input intact.

## Remaining upstream options

The pinned JAR's `-help`, `--help` and `--help-more` output and its registered
legacy aliases define this inventory. To inspect the aliases that help
omits, run `javap -p -c -classpath "$jar" net.sourceforge.plantuml.cli.CliFlag`
with the same pinned JAR. These groups remain unsupported by
the shim. Historical aliases belong to the same groups as their modern
options.

| Upstream group | Examples and legacy spellings |
|---|---|
| Exports and transforms | EPS (`-teps`), PDF (`-tpdf`), TXT/UTXT (`-ttxt`, `-tutxt`), LaTeX, HTML, SCXML, VDX, XMI and variants, Base64, Braille, `--preproc`, `--obfuscate` (`-cypher`), and sprites (`-encodesprite`, `-sprite`). |
| Input preprocessing | `--config` (`-config`), `--define` (`-D`), `--include` (`-I`), `--pragma` (`-P`), `--skinparam` (`-S`), `--theme`, `--dark-mode` and `--exclude` (`-x`). Other encodings and Word extraction (`-word`) are outside the initial input scope. |
| Batch execution and diagnostics | `--check-before-run` (`-failfast2`), `--stop-on-error` (`-failfast`), `--threads` (`-nbthread`), `--overwrite`, `--duration`, `--verbose`, `--progress-bar`, `-stdrpt`, Graphviz setup/check/debugging, statistics and reporting. |
| Metadata, URL encodings and alternative pipe protocols | Source extraction (`-metadata`), freshness checks (`-checkmetadata`), URL encoding/decoding, `-pipeimageindex`, `-pipedelimitor`, `-pipemap`, `-pipenostderr`, `-filename` and `-filedir`. |
| Other modes | GUI, headless mode selection, clipboard, splash screen, HTTP/FTP servers, language keywords, standard library and font listings, license and author displays. |

See the [OpenSpec change](../../openspec/changes/archive/2026-12-02-provide-plantuml-cli/proposal.md),
[oracle pin](../../tests/plantuml-baseline/README.md) and
[upstream CLI guide](https://plantuml.com/command-line).
