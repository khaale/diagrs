# diagrs

diagrs is a Rust library for inspecting and rendering diagrams. A frontend reads the source into a typed family model with locations in the original document. Consumers can query that model directly or render a supported family to SVG or PNG.

## Try it from a checkout

With Rust and Cargo installed, run the native CLI on the included sequence example.

```sh
cargo build --locked -p diagrs-cli
target/debug/diagrs inspect --notation plantuml --schema-version 2 --view model tests/plantuml-baseline/cases/sequence-message/input.puml
target/debug/diagrs render --notation plantuml --format svg -o sequence.svg tests/plantuml-baseline/cases/sequence-message/input.puml
```

Open `sequence.svg` to see the rendered diagram. Run `target/debug/diagrs capabilities` to list the notations, families, layouts and exporters registered in that binary.

## Coverage and entry points

- [Compatibility matrices](docs/compatibility/README.md) document verified PlantUML, Mermaid and BPMN coverage. The [example gallery](docs/compatibility/examples/README.md) pairs source files with reference images, diagrs output and diagnostics.
- The [native CLI](crates/apps/diagrs-cli/README.md) supports analysis, inspection and rendering. The [PlantUML](docs/compatibility/plantuml-cli.md) and [Mermaid CLI](docs/compatibility/mermaid-cli.md) shims document compatibility with existing commands.
- The [browser package](crates/bindings/wasm/README.md) exposes the Rust pipeline through WebAssembly and JavaScript.
- The [module architecture](docs/module-architecture.md) describes how to add frontends, semantic families, presenters, layout engines and exporters. The [roadmap](docs/roadmap.md) tracks work in progress.

## Compatibility commands

The native executable also accepts `diagrs plantuml [ARGS]` and
`diagrs mmdc [ARGS]`. Release archives include launchers for `plantuml` and
`mmdc` beside `diagrs`. Keep them in the same directory if you put that
directory on your PATH.

## CI builds

The [Test and build workflow](.github/workflows/ci.yml) runs the locked workspace
tests on Linux. A version tag matching `v*` also builds the native
executable for each target on Linux. To rebuild an existing version, dispatch the workflow at
that tag.

Download the archives from the tagged GitHub Release. The workflow creates a
draft if needed and keeps existing release assets. Release downloads are
available to readers once the draft is published. Each archive contains
`diagrs`, launchers for `plantuml` and `mmdc`, their usage guides and the
inspection schemas.
Linux x86-64 and macOS (Apple Silicon and Intel) use `.tar.gz`. Windows x86-64
uses `.zip`. The commands are under `bin/` after extraction.

For a tagged Windows build, GitHub Actions restores the MSVC CRT and Windows
SDK prepared by `cargo-xwin`. Run the workflow manually on the default branch
with `warm_windows_sdk` enabled to prepare a cache reusable across release
tags. If the cache expires, the build downloads the toolchain again.
