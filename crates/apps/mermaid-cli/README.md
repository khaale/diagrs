# Mermaid sequence CLI

Install `diagrs` from the workspace checkout or use a
[release archive](https://github.com/khaale/diagrs/releases).

```sh
cargo install --locked --path crates/apps/diagrs-cli
diagrs mmdc -i input.mmd -o output.svg
```

Release archives provide a sibling `mmdc` launcher (`mmdc.cmd` on Windows).
Keep it beside `diagrs` and put that directory on PATH for existing callers.

Supply one UTF-8 file containing a standalone `sequenceDiagram` and a named
`.svg` destination in an existing directory. The long options are `--input`
and `--output`. The binary uses the Mermaid frontend and the shared Rust
sequence renderer, with bundled Golos Text under the [SIL Open Font
License](assets/OFL.txt). The installed binary runs without Node.js or a browser.

See the [invocation matrix](../../../docs/compatibility/mermaid-cli.md) for the
upstream release, passing cases, process behavior and current limits.
