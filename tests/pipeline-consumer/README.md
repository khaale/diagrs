# Public pipeline consumer

This workspace package acts as a downstream crate. It depends on the public
`diagrs` facade and supplies its own notation, semantic family, presenter, layout
engines and CSV exporter. The fixture declares two named nodes and a directed
relation.

Run these commands from the workspace root with Cargo:

```sh
cargo test --locked -p pipeline-consumer --no-default-features
cargo tree --locked -p pipeline-consumer --no-default-features
cargo test --locked -p pipeline-consumer --no-default-features --features render
cargo tree --locked -p pipeline-consumer --no-default-features --features render
```

The analysis-only tree should contain `pipeline-consumer`, `diagrs` and
`diagrs-core`. The catalog test queries the typed model and checks that the
missing entry, `Store`, occupies bytes `16..21` of the original file. The
preceding `é` makes this a check of byte offsets.

The rendering tree adds `diagrs-graphics`. The tests decode the exported edge
coordinates, navigate from each painted edge to its authored relation and check
that a one-call column placement leaves the row default intact. With no engine
installed, the diagnostic identifies the block and the same model remains
queryable. Renaming `Café` to `Cafétéria` in the declaration and relation changes
the model's source ranges and the width used to place the exported edge.

The notation and adapters in this package exercise the M1a contracts. PlantUML
parser selection belongs to M2.
