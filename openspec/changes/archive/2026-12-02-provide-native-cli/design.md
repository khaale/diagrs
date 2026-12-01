## Public command contract

Start with `diagrs check --notation plantuml -` for stdin, `diagrs inspect --notation plantuml --view model file.puml` for catalog queries and `--view ast` for syntax. Read blocks in source order. The versioned JSON result identifies each block, family, completeness and diagnostics with source IDs and half-open UTF-8 byte ranges. Document structural identities, containment, aliases and relations, and sequence participants, messages and branch order. The facade owns these portable projections, with notation-specific and family-specific payloads. Validate against a checked-in schema and reuse it in the browser change.

`diagrs render --notation plantuml --block 1 --format svg file.puml` writes an artifact to stdout by default. Support an explicit output file, PNG, and a per-call layout engine. Number blocks from one and require a selection for ambiguous render requests. Inspect returns recoverable blocks, check returns a failing status for incomplete or invalid input, and render reports selection or pipeline failures on stderr. Document exit codes and enable scripts to distinguish validation from usage or I/O errors. `diagrs capabilities` lists the notations, families, layouts and exporters wired into this binary. Map explicit permission options to the same seven library grants and preserve default-off behavior.

## Distribution

Install package `diagrs-cli` into an isolated prefix and smoke-test its `diagrs` command. Package a versioned archive per declared supported platform and record target triples, included fonts and licensing. A consumer of the archive can render without a Rust toolchain. Installing a compatibility executable is a separate choice.
