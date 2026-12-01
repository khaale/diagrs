## Application boundary

Give the package the Cargo name `diagrs-plantuml-cli` and the executable the name `plantuml`. Document installation to an isolated prefix and selection on PATH. The CLI composes the public facade with a production font resource, the available families, layout engines and exporters. It parses argv, reads the input operands or stdin, supplies a resolver, translates per-block results into streams and files and returns a process status. Keep dialect parsing, family dispatch, permissions, rendering and encoding in their existing owners.

This package is the first compatibility shim. Install it separately from the native `diagrs` CLI and browser package. Each entry point composes the Rust facade directly. Keep the upstream process protocol local to this package. Test co-installation in an isolated prefix and package the executable for each documented native release target.

## Parity and scope

Target the executable invocation used by scripts and editors. Selecting a different executable on PATH replaces the command `plantuml`. Consumers configured with a literal `java -jar plantuml.jar` command need a one-time launcher change. The first delivery implements the planned rows of the [CLI matrix](../../../../docs/compatibility/plantuml-cli.md). The full upstream option inventory guides later work. Track legacy and modern spellings by mode and verify combinations. The pinned release's actual process behavior determines expected stdout, stderr, status, output paths and error artifacts. Report diagrs's own identity and target release in version output.

## Inputs and policy

Treat named input operands and output destinations as explicit caller choices. Additional resources requested by document contents remain subject to the library policy. Define a repeatable extension `--diagrs-allow <permission>` using the seven public permission names. Start with empty grants. File mode resolves relative includes against the including source, and stdin starts with the documented working directory as its base. Reuse the frontend's transitive checks and budgets. Document any difference from Java defaults and report unavailable capabilities accurately. Normal PlantUML format, pipe and output flags confer no grants.

## Comparison

Run a caller script twice in equivalent isolated directories with the same fixture bytes, input stream, working directory and arguments. Put each launcher first on PATH in turn. Use the existing digest-pinned Java release for reference and a release-built Rust binary for the candidate. Exercise default PNG, SVG, a file with multiple blocks, mixed success/error batches, syntax on stdin and on files, and missing/empty inputs. Compare machine-readable text and exit status for covered modes and normalize only recorded environmental differences. Decode PNG or parse SVG, check the depicted fixture content and compare output paths and image count. Geometry may differ. Inspect the filesystem and both streams even on failure. Run the Rust leg with Java unavailable.
