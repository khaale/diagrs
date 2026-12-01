# Portable inspection acceptance

The mixed fixture declares structural elements and relations, then participants
and alternative branches in a sequence diagram. The partial fixture asks for
a local include that is denied by default. Both have multibyte names. Native
and browser consumers can use the same fixtures, resource identities and
options to compare results. The shared fixture checks typed M6 syntax, styled declarations and v1 fallbacks with the same model facts.

From the repository root, build and run the external native consumer with
Python 3, `jsonschema` and Pillow.

```sh
cargo build --locked -p diagrs-cli
python3 -m pip install jsonschema pillow
python3 tests/portable-inspection/verify_native.py target/debug/diagrs
openspec validate provide-native-cli --strict --no-interactive
cargo test --locked -p pipeline-consumer --no-default-features
```

The Python driver also accepts an installed or extracted executable. It checks
the JSON Schema, byte ranges, block order and distinct identities, syntax and
model facts, partial analysis and permission enforcement. It parses SVG and
decodes PNG to confirm the render selects the requested block. It also checks
layout override precedence and exit codes.

For an archive smoke test, from the repository root on Apple Silicon macOS:

```sh
archive_dir=$(mktemp -d)
prefix=$(mktemp -d)
crates/apps/diagrs-cli/package-release.sh "$archive_dir"
tar -xzf "$archive_dir"/diagrs-*-aarch64-apple-darwin.tar.gz -C "$prefix"
PATH=/usr/bin:/bin "$prefix/bin/diagrs" capabilities
PATH=/usr/bin:/bin "$prefix/bin/diagrs" render --notation plantuml --block 1 --format svg \
  tests/portable-inspection/mixed.puml > "$prefix/component.svg"
```
