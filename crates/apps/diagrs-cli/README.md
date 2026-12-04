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

PlantUML Component, Class, Object, Use Case and Deployment default to the
bundled `graphviz-rust` engine. Select ELK with `--layout elk` or an authored
`!pragma layout elk`. State defaults to ELK. On macOS and Linux,
`--layout graphviz` selects a supported native Graphviz installation. The
`capabilities` command lists configured engine names. Native library and
plugin availability are checked on selection. [Profile and host coverage](../../../docs/compatibility/plantuml-classic-layout.md)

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

## Compatibility modes

`diagrs plantuml [ARGS]` and `diagrs mmdc [ARGS]` run the compatibility
commands in the same executable. Release bundles include sibling `plantuml`
and `mmdc` shell launchers (or `.cmd` launchers on Windows).

## Optional TALA layout

Install the native command with TALA using Rust 1.98.1 or later.

```sh
cargo +1.99.0 install --locked --path crates/apps/diagrs-cli --features tala
diagrs render --notation plantuml --engine tala --format svg diagram.puml
```

The existing `--layout` flag and its `--engine` alias override selections
authored in the input for that call. In a PlantUML header, add
`' @diagrs engine tala` to select TALA for that block. The ordinary
`!pragma layout elk` can stay in the header for Java PlantUML. The same
per-block selection applies in `diagrs plantuml --svg --pipe`.

TALA-enabled distributions include the pinned dependency's license,
third-party notices and corresponding source location.
[Build, package and verify TALA](../../../docs/compatibility/plantuml-tala.md)

## Input permissions

All seven effects start disabled on each invocation.

| Option | Scope |
| --- | --- |
| `--allow-local DIR` | Relative includes scoped to the granted directory handle, with symlinks confined inside that directory. Repeat to add roots. |
| `--allow-bundled-libraries` | The embedded PlantUML standard library subset. |
| `--allow-urls` | Grants HTTP(S) text includes and themes. |
| `--allow-url-origin ORIGIN` | Permits one scheme, host and port for URL retrieval. Repeat for additional origins. Requires `--allow-urls`. |
| `--allow-macros-and-procedures` | Macro definitions and procedure calls. |
| `--allow-functions-and-expressions` | Built-in functions and expression evaluation. |
| `--allow-conditionals` | Conditional evaluation. |
| `--allow-loops` | Bounded loops. |

URL destinations, including each redirect hop, must match a granted origin.
The native transport uses credential-free GET, follows up to five approved
redirects within five seconds per resource and bounds reads by the remaining
expansion budget and an 8 MiB total snapshot budget per input. A URL snapshot uses the final response URL as its source ID.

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

The GitHub release archives include the executable, both compatibility
launchers, their usage guides, license texts and inspection schemas. Extract
an archive and add its `bin` directory to PATH.

For a local standalone Apple Silicon archive, run
`crates/apps/diagrs-cli/package-release.sh dist`. This helper packages
`diagrs`, which also provides the compatibility modes. The binary embeds
Golos Text under the SIL Open Font License and a subset of C4-PlantUML under
MIT. The archive's `share/diagrs` directory includes license texts, theme
notices and both inspection schemas.
