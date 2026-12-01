# Structural UML reference fixtures

The four `.diagram` files supply authored text and spans for models built
directly by the [reference frontend](../../support/structural_uml_models.rs).
Each fixture exercises one structural UML domain. The object fixture
includes a located diagnostic on its last line to exercise recovery.
No notation parser or renderer is invoked for these fixtures.

[Expected facts](expected.json) are authored independently of the model
constructors and projection. Dialect tests can inspect their own input
using the version 2 model view and pass each block's `data.payload` to
the [comparison helper](../../support/structural_uml_facts.rs). The
helper resolves block-local IDs to fixture aliases and sorts relations by
kind, from, to and label. Undirected endpoint pairs are sorted by alias.
It also resolves parents and member or field owners by alias. Dialect
tests check locations and diagnostics against their own inputs.

Run the reference consumer with the analysis-only features.

```sh
CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --locked \
  -p pipeline-consumer --no-default-features --test structural_uml
```
