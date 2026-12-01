# Install the diagrs PlantUML shim

From a diagrs checkout, install the `diagrs-plantuml-cli` Cargo package into
a disposable prefix and select its `plantuml` executable on PATH.

```sh
prefix=$(mktemp -d)
cargo install --locked --path crates/apps/plantuml-cli --root "$prefix"
export PATH="$prefix/bin:$PATH"
command -v plantuml
plantuml --version
plantuml --help
plantuml -tsvg diagram.puml
plantuml --svg --pipe < diagram.puml > diagram.svg
```

Existing scripts and editor commands that call `plantuml` use the selected
executable. Configure integrations that invoke `java -jar plantuml.jar`
to call `plantuml` on PATH. The binary runs without a JVM, a Rust toolchain,
external fonts or an external Graphviz command. It can share the same prefix
with the separately installed `diagrs` command.

## Standalone archive

The declared target for this archive is Apple Silicon macOS
(`aarch64-apple-darwin`). Build from a checkout on a host with the required
Rust target and Apple linker.

```sh
crates/apps/plantuml-cli/package.sh aarch64-apple-darwin "$PWD/target/dist"
```

With a copy of the archive in the current directory, unpack and install it
into an isolated prefix.

```sh
prefix=$(mktemp -d)
mkdir "$prefix/bin"
tar -xzf plantuml-0.1.0-aarch64-apple-darwin.tar.gz -C "$prefix"
install -m 755 "$prefix/plantuml-0.1.0-aarch64-apple-darwin/plantuml" "$prefix/bin/plantuml"
export PATH="$prefix/bin:$PATH"
plantuml --version
```

The archive contains the executable and notices for the embedded assets.
It bundles the unchanged Golos Text font from
[Google Fonts revision 2441095](https://github.com/google/fonts/tree/2441095a0a400b0e55902565efb75344ffe8cfca/ofl/golostext)
under the SIL Open Font License 1.1. C4 includes come from the versioned
diagrs subset and carry the MIT license. Keep both notices with redistributed
archives.

## Diagram source permissions

Each document effect is off by default. Pass `--diagrs-allow <permission>`
once per grant. Relative local includes resolve against the including
file. All included files must stay within the canonical directory of the
selected input, or within the working directory for stdin. For example,
`plantuml --diagrs-allow local_files -tsvg src/flow.puml` allows relative
includes within `src/`. Built-in C4 includes and bounded procedures require
their respective grants. See `plantuml --help` for the grant names and
the repository's [PlantUML CLI compatibility matrix](../../../docs/compatibility/plantuml-cli.md)
for verified cases and capabilities.
