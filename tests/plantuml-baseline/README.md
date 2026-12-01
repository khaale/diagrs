# PlantUML compatibility baseline

M1 pins [Java PlantUML 1.2026.2, commit bb8550d](https://github.com/plantuml/plantuml/releases/tag/v1.2026.2).
The oracle artifact is the GPL distribution at Maven Central coordinates
`net.sourceforge.plantuml:plantuml:1.2026.2`, with SHA-256
`7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f`.
The harness checks the digest before invoking Java.

## Run from a clean checkout

Use a Java runtime (verified with OpenJDK 17), curl and uv with Python 3.10 or
later. Run these commands from the repository root. The first run downloads
the JAR and Python validation dependencies. The fixtures and include files are
in this directory.

```sh
baseline_tmp=$(mktemp -d)
curl --fail --location --silent --show-error \
  https://repo.maven.apache.org/maven2/net/sourceforge/plantuml/plantuml/1.2026.2/plantuml-1.2026.2.jar \
  -o "$baseline_tmp/plantuml.jar"

baseline() {
  UV_CACHE_DIR="$baseline_tmp/uv" uv run --no-project --script \
    tests/plantuml-baseline/check.py --jar "$baseline_tmp/plantuml.jar" "$@"
}

baseline version
baseline oracle
```

`version` reports `1.2026.2 / bb8550d`. `oracle` validates every expectation
against the JSON Schema 2020-12 fixture schema and checks the Java verdict of
every block. The harness sends each plain `@startuml` / `@enduml` block as
authored to `java -Djava.awt.headless=true -jar … -charset UTF-8 -syntax`, using
the input's directory as the working directory for relative includes. Baseline
files use independent blocks with no shared preamble. Block IDs start at 1 in
source order. Git preserves fixture source bytes across checkout line-ending
settings.

| Case | Expected Java outcome | Reviewed semantic facts |
|---|---|---|
| `nested-packages` | `DESCRIPTION`, exit 0 | Parent chain, aliases, stereotype and cross-package dependency |
| `local-include` | `DESCRIPTION`, exit 0 | Generated component, include chain, invocation, definition and resolved edge |
| `hidden-edge` | `DESCRIPTION`, exit 0 | Hidden modifier, arrow direction, endpoints, ordering preference and zero visible strokes |
| `sequence-branches` | `SEQUENCE`, exit 0 | Participant aliases, branch-local message order and activation changes |
| `invalid-sequence` | `ERROR`, exit 200, Java line 2 | Syntax error for the third authored line |
| `sequence-message` | `SEQUENCE`, exit 0 | Two implicit participants and one labeled directed message |
| `sequence-external` | `SEQUENCE`, exit 0 | Four external directions and nested lifetimes on one participant |
| `sequence-teoz-0006`, `sequence-teoz-0008` | `SEQUENCE`, exit 0 | Parallel group members, message order, endpoints, labels and activation intervals |
| `mixed-component-sequence` | `DESCRIPTION`, `SEQUENCE`, exit 0 | Two independent meanings for the same alias |

The harness exits 0 when all expected outcomes match, including Java's exit
200 and diagnostic on `invalid-sequence`. The original M1 fixtures and their include were copied byte-for-byte from the
[reference audit](../../docs/reference-audit.md). M4 adds three locally authored
cases and two unchanged Teoz blocks extracted by that audit from upstream
Java tests. Each `expected.json` records
its source and review basis. The facts were annotated by reading the authored
input and the [representation contracts](../../docs/architecture.md#compatibility-fixtures),
independently of the Rust parser dumps. Spans use half-open UTF-8 byte offsets
and file names relative to the case directory. The [M4 consumer tests](../pipeline-consumer/tests/sequence.rs)
compare the reviewed sequence facts directly against the public Rust model.

## Exercise the semantic comparator

The checked-in observation is a hand-authored sample for the comparator.
Observations put stage facts under their one-based block IDs in a `blocks`
object. The comparator checks the expected fields recursively. Extra object
fields are allowed. Arrays check length and order. The Java acceptance check
runs before each comparison.

In the same shell, run both comparisons using the same PlantUML input and
expectation. The second observation differs only by the missing ordering
hint. It retains the AST direction and the hidden model edge.

```sh
(
  set -eu
  observed=tests/plantuml-baseline/cases/hidden-edge/observed.json
  baseline compare hidden-edge "$observed"

  UV_CACHE_DIR="$baseline_tmp/uv" uv run --no-project python - \
    "$observed" "$baseline_tmp/missing-hint.json" <<'PY'
import json
from pathlib import Path
import sys

source, target = map(Path, sys.argv[1:])
observed = json.loads(source.read_text(encoding="utf-8"))
del observed["blocks"]["1"]["view"]["edges"]["A -> B"]["ordering_hint"]
target.write_text(json.dumps(observed), encoding="utf-8")
PY

  comparison_exit=0
  baseline compare hidden-edge "$baseline_tmp/missing-hint.json" \
    > "$baseline_tmp/missing-hint.log" 2>&1 || comparison_exit=$?
  cat "$baseline_tmp/missing-hint.log"
  test "$comparison_exit" -eq 1
  grep -Fx 'hidden-edge block 1: Java accepted (exit 0)' "$baseline_tmp/missing-hint.log"
  grep -F 'hidden-edge block 1 / view / edges / A -> B / ordering_hint: missing' \
    "$baseline_tmp/missing-hint.log"
)
```

The positive comparison exits 0 and reports matching semantic facts. The
negative comparison exits 1 and identifies the block, edge and missing
`ordering_hint` after reporting Java acceptance.

See the [parser reuse decision](../../docs/reference-audit.md#m1-parser-reuse-decision)
for the Rust candidate probes and resolved dependency trees.
