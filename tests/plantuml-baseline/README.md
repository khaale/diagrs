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
every block. The harness sends each `@startuml` / `@enduml` block as
authored to `java -Djava.awt.headless=true -jar … -charset UTF-8 -syntax`, using
the input's directory as the working directory for relative includes. Baseline
files use independent blocks with no shared preprocessor directives. The
harness accepts single-line and block comments before the first block and
passes a single-block document to Java in full, including its preamble.
Block IDs start at 1 in source order. Git preserves fixture source bytes
across checkout line-ending settings.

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

### Expanded corpus

The same oracle exercises these cases using their checked-in source files.
The C4 include resolves from the pinned JAR's bundled standard library. The
other inputs are self-contained. Java's syntax check verifies block types or
diagnostics. The per-block facts in `expected.json` were reviewed against the
authored source for use by stage-specific comparisons.

| Case | Expected Java outcome | Reviewed facts |
|---|---|---|
| [`multi-block`](cases/multi-block/expected.json) | Three `SEQUENCE` blocks | Block order, two block-local participants per block, and three distinct messages |
| [`c4-container`](cases/c4-container/expected.json) | `DESCRIPTION` | Bundled include, C4 aliases, titles and roles, resolved relation and its label, and authored macro call spans |
| [`c4-external-containers`](cases/c4-external-containers/expected.json) | `DESCRIPTION` | External and internal rectangle roles, directed relation and authored macro call spans. The [Java SVG](cases/c4-external-containers/java.svg) records the distinct default colors and visible text. |
| [`class-object-residual`](cases/class-object-residual/expected.json) | Eight `CLASS` blocks and five syntax rejections | Abstract classifier and Entity rows, database scope, compact crow’s-foot arrow, implicit classifiers, scoped Object endpoints and marker ownership, and recovery after a malformed qualifier |
| [`class-object-attachments`](cases/class-object-attachments/expected.json) | Four `CLASS` blocks and one syntax rejection | Object member row links, Entity inheritance, endpoint label clearance, missing member fallback and recovery after a malformed qualifier |
| [`state-residual`](cases/state-residual/expected.json) | Ten `STATE` blocks, one `SEQUENCE` block and two syntax rejections | Ordered descriptions, alias and implicit state binding, leftward and plain transitions, empty-description compartments and sibling recovery |
| [`activity-style`](cases/activity-style/expected.json) | `ACTIVITY` | Nested selectors, color declarations and the fill of each action |
| [`invalid-pragma`](cases/invalid-pragma/expected.json) | `ERROR`, exit 200, Java line 1 | Diagnostic on an incomplete pragma |
| [`project-puml-architecture`](cases/project-puml-architecture/expected.json) | `DESCRIPTION` | Component aliases, package membership and selected cross-package dependencies |
| [`project-puml-pipeline`](cases/project-puml-pipeline/expected.json) | `SEQUENCE` | Seven participants and ordered diagnostic fragments with their branch-local messages |

The project cases are the source diagrams for the published architecture
overview and request-flow figures in [puml's architecture documentation](https://github.com/alliecatowo/puml/blob/e38e45dd6c790251b67d295b4053bdd2a8fe6c34/docs/architecture.md).
Together they exercise a package-based component inventory and a sequence
with conditional diagnostic paths. Both retain their original file headers.

The upstream paths are pinned in each expectation to puml revision
`e38e45dd6c790251b67d295b4053bdd2a8fe6c34`. Use
`git hash-object --no-filters tests/plantuml-baseline/cases/<case>/input.puml`
to verify the checked-in bytes against the corresponding Git blob.
The upstream [MIT license](LICENSE-puml) accompanies the copied inputs.

| Case | Upstream Git blob |
|---|---|
| `multi-block` | `c61b3d327f049d1b9ba3a11684893fd78ee9bf60` |
| `activity-style` | `63891dc3a88b828fdced51f3c9c3259a275c7044` |
| `invalid-pragma` | `f2208dedbbe46a5c5a850586a1e78a7d8d5a9387` |
| `project-puml-architecture` | `2df1e7a1550eee7d4d120c7ea29176cab01befb0` |
| `project-puml-pipeline` | `f12c15798842d8fdc2607437cc82f31ea9cdecce` |

The C4 input comes from the locally authored
[reference audit](../../docs/reference-audit.md). Its expectation records the
original path and SHA-256.

See the [versioned M5 report](../../docs/compatibility/plantuml-m5.md) for
analysis results, the baseline comparison and the relationship negative control.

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


### Shared input and presentation

M6 adds cases for named boundaries and block-local diagnostics, local and
bundled theme source, stereotype overrides, bounded expressions and loops, and
the default structural and sequence examples. See the
[executable examples](../../docs/compatibility/plantuml.md#shared-plantuml-language-features)
for reviewed facts and analysis-stage assertions. The mixed-block case uses the
authored diagram frames for the Java verdicts and tests the commented preamble
independently through the diagrs document scanner. The URL resolver fixtures use
application snapshots and run independently of Java. In a separate loopback
syntax check the pinned Java executable fetched the outer file and reported
`cannot include nested/child.iuml`. Diagrs resolves the child against the
resolver's canonical URL as specified by the M6 application contract.

### Behavioral UML

The `activity-flow`, `state-transitions`, `timing-events` and `m8-mixed`
cases use unchanged authored inputs. Java verifies acceptance and block
types. [Rust consumer tests](../pipeline-consumer/tests/behavioral.rs) compare
the source-reviewed flow, transition and timing facts, verify byte ranges,
and exercise the same portable projectors with independently built models.
The mixed input includes Java-valid fork and relative time commands for
recovery coverage and ambiguous arrows for family recognition.

```sh
for case in activity-flow state-transitions timing-events m8-mixed; do
  baseline oracle "$case" || break
done
cargo test --locked -p pipeline-consumer --no-default-features --test behavioral
```

### Structural UML

The `m7p-class`, `m7p-object`, `m7p-use-case` and `m7p-deployment` cases
pair unchanged PlantUML input with [M7m's facts and independent models](../pipeline-consumer/fixtures/m7m/README.md).
The `m7p-mixed` case includes a Java-valid implicit endpoint to verify
recovery and block-local source ranges. Java reports
`CLASS` for both Class and Object and `DESCRIPTION` for Use Case and
Deployment. The [Rust consumer](../pipeline-consumer/tests/plantuml_structural_uml.rs)
checks the four distinct family identities, typed facts, source navigation
and v1 and v2 inspection without presentation features.

The `class-details` case adds reviewed literal, classifier, visibility and
signature facts. Generic parameters are accepted and a Java-accepted quoted
default still exercises located recovery. The original `class-er` case pins
array and nested generic member types, colored spots, quoted multiplicities,
composition, ER fields and crow’s-foot markers, and separate Sequence controls.
[Paired renders](../../docs/compatibility/examples/class-er.md)
At `1a0f1a2`, the mixed-fixture consumer verified four unsupported diagnostics
on the enum declaration, its two literals and the closing brace (byte ranges
`76..90`, `93..96`, `99..102` and `103..104`). It also verified a resolution
diagnostic on `Child --> Missing` (`133..150`). The updated consumer asserts
the enum inventory and the surviving resolution diagnostic.

```sh
for case in m7p-class m7p-object m7p-use-case m7p-deployment m7p-mixed class-details class-er; do
  baseline oracle "$case" || break
done
cargo test --locked -p pipeline-consumer --no-default-features --test plantuml_structural_uml
```
