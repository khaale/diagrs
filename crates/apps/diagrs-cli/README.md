# Native diagrs command

```sh
diagrs capabilities
diagrs check --notation plantuml - < mixed.puml
diagrs inspect --notation plantuml --view model mixed.puml
diagrs inspect --notation plantuml --view ast -
diagrs render --notation plantuml --block 1 --layout elk --format svg mixed.puml
diagrs render --notation plantuml --block 2 --layout sequence --format png -o sequence.png mixed.puml
```

All input is UTF-8. Use a file path or `-` for stdin. Stdin has source ID
`<stdin>` and resolves relative local includes from the working directory.
File input uses the supplied path as its entry source ID and resolves local
includes relative to the including file. Resolved local include IDs are
canonical paths. Blocks are numbered from one in source order. A single block
may be rendered without a selection. The layout override applies only to
that render request and takes precedence over a layout directive in the source.

| Command | Standard output | Standard error |
| --- | --- | --- |
| `capabilities` | JSON with the version, inspection schema version, notations, families, layouts by family and exporters | Errors |
| `check` | Empty | Located diagnostics if analysis is incomplete |
| `inspect` | One JSON document conforming to the selected portable inspection schema (v1 by default), including document and block diagnostics | Usage and I/O errors |
| `render` | SVG or PNG bytes, or empty when `-o FILE` is used | Diagnostics, selection failures, layout warnings and errors |

Select v2 with `inspect --schema-version 2` for per-block projection outcomes, typed shared
PlantUML commands and authored declaration styles.
Find both schemas in `crates/diagrs/schemas/` in the
source checkout and in `share/diagrs` alongside this guide in an extracted
release.

Pass `--help` or `--version` for command metadata. Exit statuses are shared
across commands.

| Status | Meaning |
| --- | --- |
| 0 | Success. Inspection includes recoverable or document-level errors in JSON. |
| 1 | Validation failure in `check` or in the selected input to `render`. |
| 2 | Invalid arguments or block selection, or host I/O failure. |
| 3 | Rendering pipeline failure, such as a layout engine unavailable for the selected family. |

## Input permissions

All seven effects start disabled on each invocation.

| Option | Scope |
| --- | --- |
| `--allow-local DIR` | Relative includes scoped to the granted directory handle, with symlinks confined inside that directory. Repeat to add roots. |
| `--allow-bundled-libraries` | The embedded PlantUML standard library subset. |
| `--allow-urls` | Enables the frontend permission gate for URLs. The native CLI resolver supplies local and bundled resources and refuses URL destinations. |
| `--allow-macros-and-procedures` | Macro definitions and procedure calls. |
| `--allow-functions-and-expressions` | Built-in functions and expression evaluation. |
| `--allow-conditionals` | Conditional evaluation. |
| `--allow-loops` | Bounded loops. |

Unlisted targets and local paths that escape all granted roots are denied.
Each grant covers its own effect, so C4 procedures may require both the bundled
library grant and evaluation grants. Includes use the facade's default input
budgets. The resolver caps individual resource snapshots at 8 MiB.

## Install and distribute

From the repository root, install from source into an isolated prefix:

```sh
cargo install --locked --path crates/apps/diagrs-cli --root "$prefix"
"$prefix/bin/diagrs" capabilities
cargo uninstall --root "$prefix" diagrs-cli
```

The versioned binary archive currently targets Apple Silicon macOS
(`aarch64-apple-darwin`). It is built and smoke-tested on that target.
Build it on the supported host with
`crates/apps/diagrs-cli/package-release.sh dist`. Extract
`diagrs-0.1.0-aarch64-apple-darwin.tar.gz` into an empty prefix and add
`$prefix/bin` to `PATH`. The binary needs neither Cargo nor separately
installed fonts at runtime. It embeds Golos Text under the SIL Open Font
License and includes the bundled C4-PlantUML subset under MIT. The archive
includes their license texts, the Toy and Cerulean theme notices and both inspection schemas in
`share/diagrs`. To uninstall the archive, remove `bin/diagrs` and
`share/diagrs` from that prefix.

A separate compatibility package may install `bin/plantuml` into the same
prefix. Each command has its own argv and owns its own installed binary.
