# Mermaid sequence CLI

Install the optional `diagrs-mermaid-cli` Cargo package from the workspace
checkout. It provides the `mmdc` binary alongside the separately installed
`diagrs` and `plantuml` commands.

```sh
cargo install --locked --path crates/apps/mermaid-cli
mmdc -i input.mmd -o output.svg
```

Supply one UTF-8 file containing a standalone `sequenceDiagram` and a named
`.svg` destination in an existing directory. The long options are `--input`
and `--output`. The binary uses the Mermaid frontend and the shared Rust
sequence renderer, with bundled Golos Text under the [SIL Open Font
License](assets/OFL.txt). The installed binary runs without Node.js or a browser.

See the [invocation matrix](../../../docs/compatibility/mermaid-cli.md) for the
upstream release, passing cases, process behavior and current limits.
