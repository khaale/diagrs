# PlantUML compatibility command

Install `diagrs` from the workspace checkout or use a
[release archive](https://github.com/khaale/diagrs/releases). The standalone
`diagrs` executable accepts the same PlantUML arguments after `plantuml`.

```sh
cargo install --locked --path crates/apps/diagrs-cli
diagrs plantuml --version
diagrs plantuml -tsvg diagram.puml
diagrs plantuml --svg --pipe < diagram.puml > diagram.svg
```

Release archives provide a sibling `plantuml` launcher (`plantuml.cmd` on
Windows). Keep it beside `diagrs` and add that directory to PATH for existing
scripts and editor commands. Configure integrations that invoke
`java -jar plantuml.jar` to call the launcher or `diagrs plantuml`.

The command runs without a JVM, external fonts or an external Graphviz command.
Component, Class, Object, Use Case and Deployment default to the bundled
`graphviz-rust` engine. Use `!pragma layout elk` to select ELK. State uses
ELK by default. Placement and export failures report an error to standard error.
See the [compatibility matrix](../../../docs/compatibility/plantuml-cli.md) for
the verified flags and invocation behavior.
