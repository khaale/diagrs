# PlantUML process conformance

The comparison uses the GPL Java PlantUML 1.2026.2 JAR whose SHA-256 is
recorded in the [baseline](../plantuml-baseline/README.md). Each leg
runs the same caller with `plantuml` selected on PATH.

## Expected observations

| Case | Expected status, streams and artifacts from Java |
|---|---|
| Help/version | 0, stdout only. The shim reports its own version and comparison target. |
| File rendering | 0 and quiet. PNG by default. Explicit PNG/SVG through legacy and modern switches. |
| Multiple blocks and relative output | One image per block, numbering from `_001` after the first unnamed image. Resolve relative output against the input's directory. |
| Absolute output | Resolve against the supplied absolute directory. Retain the basename including spaces. |
| File discovery | A directory scans immediate child files. A quoted recursive glob finds matching files at every depth, including the base directory. |
| File check | 0 for successfully checked blocks. 200 and a summary on stderr for invalid syntax. No images. |
| Mixed render | 200, otherwise normal outputs plus a valid error image per erroneous block. Report the first failing source line per file on stderr. |
| Pipe render | 0, binary PNG or SVG on stdout only. Concatenate complete artifacts for multiple blocks. Syntax errors exit 200, emit error images on stdout and error records on stderr. |
| Granted local include selectors | The shim and pinned Java expand the first block for numeric, named and missing suffixes. The shim requires the local grant and honors named subparts. |
| Stdin syntax | 0 with type and count lines. Syntax errors exit 200 and put the error record on stdout only. The error line is zero-based relative to the opening delimiter. |
| Missing file or no glob matches | 50, empty stdout, `No file found` on stderr. A mixed batch ignores unmatched operands if any input is found. |
| File with no diagram | Rendering emits a file warning and exits 100 if there are no diagrams in the batch. File check exits 100 with only the final summary. |
| Empty stdin | 50 with both streams empty. Undelimited nonblank stdin is treated as diagram body text. |
| Unsupported format or option | The shim rejects the request before emitting artifacts and diagnoses the missing capability. |

## Reproduce the comparison

Use Java (verified with OpenJDK 17), Python 3.10 or later with Pillow, and
the digest-pinned JAR from the [baseline setup](../plantuml-baseline/README.md).
From the repository root, build and package the unified CLI on a Unix host,
then run the external suite.

```sh
target=$(rustc -vV | sed -n 's/^host: //p')
cargo build --locked --release --target "$target" -p diagrs-cli
python3 .github/package-native.py "$target" --smoke
work=$(mktemp -d)
tar -xzf "target/dist/diagrs-$target.tar.gz" -C "$work"
bin="$work/diagrs-$target/bin"
python3 tests/plantuml-cli/check.py \
  --jar /path/to/plantuml-1.2026.2.jar \
  --plantuml "$bin/plantuml" \
  --native-cli "$bin/diagrs"

cargo check --locked -p diagrs --no-default-features
openspec validate provide-plantuml-cli --strict --no-interactive
```

The Python driver uses an absolute Java path in the oracle's launcher and keeps
each launcher directory as the leg's entire PATH. It creates fresh working
directories, asserts the status and both streams, checks the complete output
tree, parses SVG labels and decodes PNG pixels. The PNG negative control
changes one source label and checks that the pixels change. The live-stdin
probe reads the initial PNG bytes and the syntax record before closing stdin. The final group
exercises the shim permissions and unsupported operations independently.

## Verified results

On Apple Silicon macOS with OpenJDK 17, the comparison passed 61 paired
invocations and 88 shim-specific cases after M6. Both executables passed
the live stdin probes. OpenSpec strict validation, the analysis-only build and the
workspace tests with all features passed.

The isolated Cargo installation and the extracted `aarch64-apple-darwin`
archive both rendered SVG on a JVM-free PATH. A build of
`provide-native-cli` shared the same prefix successfully. Each command
resolved to its own binary and independently rendered the fixture.

## Verify the installed and co-installed commands

Supply the unpacked `plantuml` launcher with `--plantuml` and its sibling
executable with `--native-cli` to run the suite against a release archive. It checks both PATH resolutions, confirms that Java is absent and
renders the same sequence to SVG with each command. On the local block fixture, it also verifies that native `diagrs` honors both selectors.

Installation and archive usage are in
[the shim README](../../crates/apps/plantuml-cli/README.md). Java is required
only to run the reference leg. The [compatibility matrix](../../docs/compatibility/plantuml-cli.md)
summarizes the verified workflows and their scope.
