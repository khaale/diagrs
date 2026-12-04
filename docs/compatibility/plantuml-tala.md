# Optional native TALA layout

The `tala` Cargo feature exposes full TALA layout in the Rust facade
and native diagrs command. The existing PlantUML DOT and ELK engine choices
remain the defaults for their existing profiles. The browser build has no TALA
engine. The [evaluation](structural-tala-evaluation.md) records comparative
layout cost and readability, including experimental frozen rerouting.

## Authoring

```plantuml
@startuml
!pragma layout elk
' @diagrs engine tala

package Presentation as presentation {
  component Controller
}
package "Data Transfer Objects" {
  ' @diagrs tala near presentation
  ' @diagrs tala direction right
  ' @diagrs tala position left=420 top=160
  component OrderDTO
}
Controller --> OrderDTO : creates
@enduml
```

Put the engine comment in the initial header, on either side of the layout
pragma. Put package hints in the initial comments inside the package braces.
The containing package is the subject, including unaliased and nested packages.
Comments supplied by expansion stay inert. A retained conditional package
keeps its own authored hints. The proximity target is resolved in the same
diagram. Directions are
`up`, `down`, `left` and `right` and apply within the package. A position
specifies the exact top-left in root layout coordinates. The shared presenter
fits the canvas independently when painting. Proximity is a preference
whose visual effect depends on the graph and its other constraints.

| Construct | Verified scope | Evidence |
| --- | --- | --- |
| Diagram-scoped engine selector and ordinary layout pragma | Separate authored spans, explicit call precedence, ordered mixed CLI pipe output, and a located unavailable-engine error with analysis available | [Pipeline tests](../../tests/pipeline-consumer/tests/plantuml_tala.rs) and [native replay](../../openspec/changes/add-structural-tala-layout/verification/replay.py) |
| Package-local `near`, `direction` and `position` | Nested unaliased Component packages, local flow, exact positions or a constraint diagnostic, errors for invalid hints only when TALA is selected | [Public fixtures](../../tests/pipeline-consumer/fixtures/plantuml-tala/) and pipeline tests |
| Full structural layout | Deterministic Component boxes, hierarchy, routes and measured labels, with shared note presentation and SVG/PNG export | Pipeline tests and native replay |
| Required geometry | Exact authored ports and Object member-row attachment produce TALA errors. Required edge sides and unfulfilled fixed geometry are also rejected. | [Anchor and row fixtures](../../openspec/changes/evaluate-structural-tala/harness/fixtures/) and native replay |
| Cross-engine isolation | Java PlantUML 1.2026.2 keeps visible SVG and PNG output. Explicit ELK and Rust DOT keep their SVG output. | Native replay with and without the diagrs comments |

TALA uses the measured graph, appearance, bounded seeds 1–3 and a single
candidate worker. Its route mapping covers the evaluated Component profile.
Class, Object, Use Case, Deployment and State share the measured graph
adapter and have limited coverage here. Notes are placed by the shared
presenter, with no routing clearance reserved for them. Hidden rank edges,
per-edge direction and track preferences, compound terminal preferences,
and packing links can produce warnings. The adapter returns errors for
unsupported required geometry.

## Build and distribution

The evaluated [d2-rs source revision](https://github.com/nelsonjchen/d2-rs/tree/3d5c615d23b8b567373c6f9fedc28df4adac03c8)
is pinned in Cargo and recorded in the lockfile. The registry release numbered
0.1.11 was built from a different revision. Cargo resolves the optional Git
source on a cold checkout, including for a disabled lockfile resolution. The
active dependency tree omits the TALA adapter, D2 crates and their additional
dependencies when the feature is disabled. Neither engine configuration nor
the minimum compiler of the default profile changes.

D2 Core and TALA declare MPL-2.0 and Rust 1.98.1. Native verification uses
Rust 1.99.0 with TALA and Rust 1.93.1 for the default build. The dependency
contains D2/TALA-derived code and Go BSD-3-Clause and Apache-2.0 portions
covered by its upstream third-party notices. The optional native package
includes the original license and notices, the exact source URL and notices
for the active Rust dependencies. Use the same target and feature for the
build and packaging step.

```sh
target=$(rustc -vV | sed -n 's/^host: //p')
cargo +1.99.0 build --locked --release --target "$target" -p diagrs-cli --features tala
RUSTUP_TOOLCHAIN=1.99.0 python3 .github/package-native.py "$target" --tala --smoke
```

## Verification results

On arm64 macOS, the public Spring-style fixture exported a 1,885 × 1,000 PNG.
Each individual hint changed the public layout compared with automatic TALA.
The private Spring Boot fixture exported a 2,245 × 1,794 PNG. Both replays
produced repeatable TALA SVG, identical ordered batch and singleton SVG
artifacts, byte-identical Java PNGs and matching visible Java SVG. Only
Java SVG source-line attributes shifted with the extra comments. Explicit
ELK and Rust DOT SVGs were byte-identical with and without the directives.

The independent verification passed 51 TALA, classic and ELK tests with
the optional engine enabled and four focused tests with it disabled.
The five native Graphviz controls also passed separately with Graphviz
14.1.5. Both Cargo profiles resolved from an empty cache. Native packaging
smoke tests on the arm64 binaries confirmed that the TALA-enabled package
contains the source index and license notices and the default package
retains its existing notice inventory.

## Reproduction

Run from the repository root. Build both profiles sequentially in the same
target directory and save their executables outside Git.

```sh
scratch=$(mktemp -d)
export CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo build --locked -p diagrs-cli
cp target/debug/diagrs "$scratch/diagrs-disabled"
cargo +1.99.0 --config 'profile.dev.package.d2-rs-tala.opt-level=1' \
  build --locked -p diagrs-cli --features tala
cp target/debug/diagrs "$scratch/diagrs-enabled"
cargo +1.99.0 --config 'profile.dev.package.d2-rs-tala.opt-level=1' \
  test --locked -p pipeline-consumer --features tala,classic-layout \
  --test plantuml_tala --test plantuml_classic_layout --test plantuml_elk_fidelity
cargo test --locked -p pipeline-consumer --features render --test plantuml_tala
```

Use the [pinned Java JAR](../../tests/plantuml-baseline/README.md). Add
`--private-spring /path/to/spring.puml` to replay the privately supplied input,
which uses the bundled-theme permission. Keep the fixture and outputs local.

```sh
python3 openspec/changes/add-structural-tala-layout/verification/replay.py \
  --cli "$scratch/diagrs-enabled" --without-tala "$scratch/diagrs-disabled" \
  --jar /path/to/plantuml-1.2026.2.jar
openspec validate add-structural-tala-layout --strict --no-interactive
```
