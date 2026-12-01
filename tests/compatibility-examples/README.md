# Publishing compatibility examples

The [PlantUML support matrix](../../docs/compatibility/plantuml.md) links to the
[generated examples](../../docs/compatibility/examples/README.md). Each case
uses one JSON description to check the public consumer API and publish the
same verified observations with the original input and SVG output. Selected cases also publish PNG from the same scene.

Run these commands from the repository root with Rust, Cargo and uv. The script
pins the same Python schema validator as the PlantUML baseline.

```sh
# Regenerate all example pages and SVG assets.
uv run --no-project --script tests/compatibility-examples/publish.py

# Re-execute every case, compare generated files byte for byte and check links.
uv run --no-project --script tests/compatibility-examples/publish.py --check

# Verify analysis without compiling a renderer or writing generated files.
uv run --no-project --script tests/compatibility-examples/publish.py --analysis-only
```

All modes run the public Rust consumer. Generation and `--check` enable its
structural and sequence rendering features and use the repository's pinned
font. The check reports missing, stale and unexpected files in the generated
directory. It checks repository-relative links and Markdown anchors. After removing or renaming a case, remove its retired assets as
well. No mode runs Java. The upstream sections cite recorded results from
the [separate pinned Java syntax oracle](../plantuml-baseline/README.md).

## Adding a case

Add `cases/<id>.json` using [the version 1 schema](case.schema.json).
The filename matches the stable lowercase case ID. The runner currently
dispatches `plantuml` cases.

| Field | Meaning |
|---|---|
| `title`, `description` | English page title and a short description of the behavior and limits. |
| `input` | Source identity `name` and repository-relative `file`. Files are read as UTF-8 without changing their bytes or line endings. |
| `resources` | Local inputs, in display order. Each uses the same fields as `input`. The resolver matches a request relative to its including source identity, or an exact HTTP(S) URL, against these supplied snapshots. The runner uses only the supplied snapshots. |
| `bundled_sources` | Resolved bundled source identities and repository files. The page links to the original files. The check compares their contents with the snapshots returned by the public bundled resolver. |
| `permissions` | Explicitly enabled grants. Omitted grants remain off. |
| `upstream` | Optional corpus expectation file providing recorded Java syntax results. |
| `previews` | One entry per block in input order. Use `{"engine":"elk"}` or `{"engine":"sequence"}` for renderable models, including partial ones, and `{"unavailable":"no-family-model"}` for blocks with no model. Add `"png":true` to an engine entry to publish PNG alongside SVG. Add `svg_facts` to check ordered labels and box fills or sorted path colors in the exported SVG. An unexpected export error fails the case. |
| `assertions` | Reviewed observations, in display order. Each has a heading `label`, an observation JSON pointer `at` and one expectation source. |

An assertion uses `equals` for an exact value, `matches` for a recursive object
subset, or `from` with a repository-relative `file` and JSON pointer `at` to
apply the corpus subset comparator to an existing reviewed fact. Arrays
preserve order and require the same length, including in subset comparisons.
For example, the following verifies the published case's message inventory
against an existing corpus field. The consumer's block keys are one-based
strings, while JSON pointer indexes into the corpus block array are zero-based.

```json
{
  "label": "Message endpoints and labels",
  "at": "/blocks/1/model/messages",
  "from": {
    "file": "tests/plantuml-baseline/cases/sequence-message/expected.json",
    "at": "/blocks/0/facts/model/messages"
  }
}
```

The [consumer queries](../pipeline-consumer/support/plantuml_observation.rs)
define which model, AST, presentation and diagnostic fields are available.
Resolver requests are recorded in `/resource_requests` in call order.

Choose observations that distinguish the claimed behavior from regressions.
Include the surviving model and located diagnostics for a partial case.
Use reviewed facts from the corpus wherever they already exist. Source
ranges use zero-based UTF-8 byte offsets with an exclusive end.

Regenerate the outputs, add a direct Markdown page link from each relevant
compatibility matrix row, then run `--check`. The examples index is generated
from the same case descriptions.
