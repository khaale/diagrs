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

The analysis-only tree contains the facade, core, PlantUML and the
structural and sequence families. The catalog test queries the typed model and checks that the
missing entry, `Store`, occupies bytes `16..21` of the original file. The
preceding `é` makes this a check of byte offsets.

The rendering tree adds graphics, ELK and the SVG and PNG adapters. The tests decode the exported edge
coordinates, navigate from each painted edge to its authored relation and check
that a one-call column placement leaves the row default intact. With no engine
installed, the diagnostic identifies the block and the same model remains
queryable. Renaming `Café` to `Cafétéria` in the declaration and relation changes
the model's source ranges and the width used to place the exported edge.

The test notation and its adapters exercise the M1a contracts.

## PlantUML component analysis (M2)

The consumer registers the PlantUML frontend and structural family alongside
its own notation and inventory family. It uses the public facade and
concrete frontend APIs to inspect the M1 fixtures and the M2 component cases.

```sh
cargo test --locked -p pipeline-consumer --no-default-features
cargo tree --locked -p pipeline-consumer --no-default-features -e normal,build
python3 tests/pipeline-consumer/check-m2-oracle.py /path/to/plantuml-1.2026.2.jar
```

Use the [pinned Java artifact](../plantuml-baseline/README.md) for the oracle
command. The invalid declaration is rejected on Java line 2. Java accepts the
note fixture, which diagrs classifies as unsupported. Java also rejects the
unrecognized command fixture. The Rust frontend reports that command as
unrecognized, based on its own grammar coverage, and returns both recognized
components.

The public path for source inspection is `Document::scan`,
`Document::expand_with_options` with an application-provided `IncludeResolver`,
and `ExpandedBlock::parse`. See [the input permissions example](#plantuml-input-permissions-m4a)
for the grants used by this consumer.
A concrete AST can be lowered with `Ast::analyze`. Expanded command spans are
half-open byte ranges scoped to an expansion snapshot. Their origins point
back to the authored command, the ordered include sites, and the invocation
sites and procedure-body commands when there was an expansion. Use
`Origin::location` when reporting a catalog match problem, so generated
elements point to the outermost invocation.

M2 covers package and component containers, component and interface
declarations, ports, component references and selected arrows, and structured
style properties. It expands caller-resolved relative includes and local
procedures with positional literal arguments. Component names and aliases
resolve in command order within the block. The first occurrence establishes
containment. A later explicit component declaration can supply the display
name and origin for an existing bracketed reference. New plain endpoints
default to interfaces and new bracketed endpoints introduce components.
Check `Block::completeness` or `Block::validate_strict` before using a result
as a complete inventory. The consumer owns role selection and catalog
matching.


## Component rendering (M3)

The [M3 fixtures](fixtures/m3/README.md) exercise the production structural
pipeline and the extension points through the same public facade. See the
[ELK evaluation](../../crates/layouts/elk/README.md) for placement evidence
and the [shared rendering contracts](../../crates/diagrs-graphics/README.md)
for SVG, PNG and rasterization evidence.


## PlantUML sequence analysis (M4)

The [sequence analysis tests](tests/sequence.rs) use the public PlantUML AST
and facade with presentation disabled. They compare model queries against
the [baseline JSON expectations](../plantuml-baseline/README.md), including two
unchanged upstream Teoz inputs. They also check command origins, branch
separators, the directive and marker spans, and recovery of a rejected block
alongside complete sibling blocks.

```sh
cargo test --locked -p pipeline-consumer --no-default-features --test sequence
cargo tree --locked -p pipeline-consumer --no-default-features -e normal,build
```

The analysis tree includes only the facade, core, PlantUML, structural and
sequence packages. The [sequence layout module](../../crates/layouts/sequence/README.md)
and [shared output contracts](../../crates/diagrs-graphics/README.md) record
the placement and export evidence.


## PlantUML input permissions (M4a)

Applications that expand includes and procedures can grant both explicitly.

```rust
use diagrs::plantuml::{Document, InputOptions, InputPermissions, PlantUml, NOTATION};

let options = InputOptions {
    permissions: InputPermissions {
        local_files: true,
        macros_and_procedures: true,
        ..InputPermissions::default()
    },
    ..InputOptions::default()
};

let doc = Document::scan(&source);
let expanded = doc.expand_with_options(0, &resolver, options).unwrap();
app.register_frontend(NOTATION, PlantUml::with_options(resolver, options));
```

`Document::expand`, `PlantUml::new` and `PlantUml::default` use restrictive
defaults. Passing a resolver alone grants no permission. Each registered
frontend owns its options. The facade uses those options when analyzing source
for a render. Rendering an analyzed block consumes the existing model.

| `InputPermissions` field | Fixture-backed input effects |
|---|---|
| `local_files` | Expands relative includes and local theme files through the caller's resolver. |
| `bundled_libraries` | Resolves approved bundled includes and themes, including C4 and Toy. |
| `urls` | Resolves approved HTTP(S) snapshots and relative children through the caller's resolver. |
| `macros_and_procedures` | Expands supported positional procedure calls with invocation provenance. |
| `functions_and_expressions` | Runs the bounded scalar operations and return functions exercised by the TIM fixtures. |
| `conditionals` | Selects branches in supported TIM conditional blocks with the expression grant. |
| `loops` | Runs supported TIM while loops with the expression grant and request budget. |

All seven fields default to `false`. A `PolicyDenied` diagnostic names the
permission and points at the authored request, including requests reached inside
an include or a procedure. Denied commands remain inspectable as recovery
nodes. `Unsupported` is used when the permission is granted and coverage is
missing. Recovery can still return the unaffected inventory. Call
`Block::validate_strict` when completeness is required.

Implement `IncludeResolver::resolve_resource` to receive the typed target and
authored request span and report a rejected destination with
`ResourceError::Denied`. The resolver owns allowed roots and identities. It
must check canonical paths and any redirect before reading the destination,
and return the resolved identity for nested requests. The existing path-based
resolver and closure forms adapt to relative file requests. Callers remain
responsible for enforcing their resource restrictions with those forms as well.
An HTTP(S) snapshot identifies itself by its canonical URL so relative child
requests stay in the URL class. A network resolver can implement
`resolve_url` to receive the remaining byte budget and report
`UrlResourceError::LimitExceeded` apart from denial and unavailability.
The default URL method returns `None` to delegate to `resolve_resource`
with the legacy URL identity, including literal exclamation marks. A hyperlink is source data and never triggers a resolver call.

`ExpansionLimits` defaults to 32 simultaneous include and procedure frames,
10,000 resolver attempts and procedure expansions, and 8 MiB of included and
substituted command bytes. The byte budget counts a newline per command and
includes intermediate generated input. A separate counter uses the same byte
ceiling for all URL snapshots, including unselected frames and comments. The
depth cap can be lowered. The
facade shares the budget across all blocks in the current document. Direct
expansion has a fresh budget for the selected block. A limit hit reports a
located `ExpansionLimit` diagnostic and leaves analysis incomplete.

```sh
cargo test --locked -p pipeline-consumer --no-default-features --test input_permissions
cargo test --locked -p pipeline-consumer --features render --test input_permissions
```


## Shared PlantUML language and theme (M6)

```sh
cargo test --locked -p pipeline-consumer --features render,sequence-render --test plantuml_shared
uv run --no-project --script tests/compatibility-examples/publish.py --check
```

The consumer tests check URL resolution, policy denial before dispatch,
resolution failure, budget exhaustion, invocation provenance and unchanged text
placement after an inline fill override. The [compatibility matrix](../../docs/compatibility/plantuml.md#shared-plantuml-language-features)
links the component and sequence views to the reviewed oracle inputs and
generated previews.

## Portable inspection registration

Run `cargo test -p pipeline-consumer --no-default-features --test portable_inspection`.
The fixture links PlantUML and a consumer-owned catalog frontend to the same
structural family. It checks equivalent facts, notation-specific ASTs and
authored ranges, then registers an independent inventory projection with its
own JSON Schema. Recovery cases exercise absent models, absent projectors and
schema-invalid payloads alongside usable sibling blocks. Use
`cargo tree -p pipeline-consumer --no-default-features -e normal` to inspect
the analysis-only dependency graph.
