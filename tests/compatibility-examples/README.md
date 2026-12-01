# Publishing compatibility examples

The [generated examples](../../docs/compatibility/examples/README.md) cover
[PlantUML](../../docs/compatibility/plantuml.md) and [BPMN](../../docs/compatibility/bpmn.md).
Each case uses one JSON description to check the public consumer API and publish
the original input, verified observations and a comparison with a pinned upstream renderer. Each SVG opens at full size from the page. Selected diagrs
cases also publish PNG from the same scene. Open the [HTML gallery](../../docs/compatibility/examples/index.html)
in a browser to compare all blocks offline, search cases, inspect their source and open full-size previews.
Choose **Print / Save PDF** and save from the browser print dialog. Clear the search to
export every case, or filter first to export just the visible cases. The print layout
uses one diagram block per A3 landscape page. Enable background graphics when offered.

The gallery preserves the reference rendered with the source's own settings. For each
accepted Java `DESCRIPTION` or `CLASS` block it also runs the pinned JAR with `-Playout=elk`
on the same bytes. Each successful alternate has its own SVG digest in the manifest.
Both Markdown and HTML show Java ELK next to diagrs first, followed by the
conventional Java reference. A byte-identical result from an authored ELK
pragma is displayed once. An ELK crash produces a diagnostic in the ELK
position even when Java returns zero, with the conventional image still
available separately. The ports and styles fixtures expose this issue in
1.2026.2. The shared component fixture also shows
`Unused` in the ELK rendering despite its authored hide directive. The sequence
and modern activity cases in this corpus use their respective PlantUML layout paths.

Run these commands from the repository root with Rust, Cargo and uv. The script
pins the same Python schema validator as the PlantUML baseline.

```sh
# Regenerate pages and diagrs assets using recorded upstream evidence.
uv run --no-project --script tests/compatibility-examples/publish.py

# Re-execute every case, compare generated files byte for byte and check links.
uv run --no-project --script tests/compatibility-examples/publish.py --check

# Verify analysis without compiling a renderer or writing generated files.
uv run --no-project --script tests/compatibility-examples/publish.py --analysis-only

# Exercise fixture, resource and SVG drift detection without Java.
uv run --no-project --script tests/compatibility-examples/test_upstream.py
```

These three modes are Java-free. Generation and `--check` enable the public
Rust consumer's structural, sequence, Activity data, and remaining UML rendering features with the pinned
font. BPMN generation enables authored process rendering. They validate recorded fixture and SVG digests. The check also detects
missing, stale and unexpected files, and checks repository-relative links
and Markdown anchors. Remove retired generated assets after renaming or
removing a case.

## Refreshing the Java PlantUML evidence

Use the [baseline JAR](../plantuml-baseline/README.md), a JDK and Graphviz
(`dot` on PATH). Both oracle modes check the existing baseline SHA-256 before
running Java. The first command refreshes the recorded results and regenerates
the gallery. The second independently replays the upstream renders and compares
the results and SVG bytes. It skips Cargo and writes no gallery files.

```sh
uv run --no-project --script tests/compatibility-examples/publish.py --refresh-upstream /path/to/plantuml.jar
uv run --no-project --script tests/compatibility-examples/publish.py --verify-upstream /path/to/plantuml.jar
```

Append `--case c4-container` to refresh Java evidence for that case. Repeat
`--case` to refresh several cases together.
The publisher rebuilds the combined gallery with recorded Java evidence for the other cases.
Refresh the full gallery if the
renderer environment changes. For smaller Cargo builds, set
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`.

Each case runs in a temporary directory with its authored input and declared
local resources. Each framed block goes to Java as bytes in source order.
The publisher uses the JAR's bundled libraries and themes. Java runs in
PlantUML's allowlist profile with the staged directory as its file allowlist
and an empty URL allowlist for ordinary fixtures. For URL fixtures, the
[offline launcher](FixtureUrlOracle.java) uses the JDK's source-file mode to
invoke the same pinned Java entry point and responds to HTTP(S) requests only
with the exact declared snapshots. A missing identity returns a local error.
Both URL cases record Java's actual nested-include diagnostic under this
transport. Diagrs permissions apply to the diagrs side. This lets a page
show the Java rendering alongside a diagrs permission diagnostic for the
same source and local resources. Java syntax rejections show the renderer's
reported line and diagnostic.

The [reference manifest](../../docs/compatibility/examples/upstream-previews.json)
records the renderer version, build and JAR digest, host platform, Java and
Graphviz versions, fixture paths and identities, SHA-256 digests of the
source, resources, offline launcher, blocks and reference SVGs, and links
through the recorded paths to reviewed corpus
provenance where available. SVG export uses UTF-8 and PlantUML's
`-nometadata` flag. The publisher preserves the SVG bytes it receives.
Byte-for-byte replay requires the same Java, Graphviz and host font
environment. The SVGs can differ in orientation and geometry between
renderers, and Java's geometry can also vary across hosts.

## Adding a case

Add `cases/<id>.json` using [the version 1 schema](case.schema.json).
The filename matches the stable lowercase case ID. The runner dispatches
`plantuml` and `bpmn` cases.

| Field | Meaning |
|---|---|
| `title`, `description` | English page title and a short description of the behavior and limits. |
| `input` | Source identity `name` and repository-relative `file`. Files are read as UTF-8 without changing their bytes or line endings. |
| `resources` | Local inputs, in display order. Each uses the same fields as `input`. The resolver matches a request relative to its including source identity, or an exact HTTP(S) URL, against these supplied snapshots. The runner uses only the supplied snapshots. |
| `image_resources` | Binary image snapshots using the same identity fields. Java stages these bytes alongside the source. The diagrs observer serves the bytes through the image resolver under the declared grants. |
| `bundled_sources` | Resolved bundled source identities and repository files. The page links to the original files. The check compares their contents with the snapshots returned by the public bundled resolver. |
| `permissions` | Explicitly enabled grants. Omitted grants remain off. |
| `upstream` | Optional corpus expectation file providing reviewed Java syntax results and fixture provenance. |
| `previews` | One entry per block in input order. Use `{"engine":"elk"}`, `{"engine":"sequence"}`, `{"engine":"activity"}` `{"engine":"timing"}` or `{"engine":"outline"}` for renderable models, including partial ones, and `{"unavailable":"no-family-model"}` for blocks with no model, or `{"unavailable":"no-render-pipeline"}` when analysis has a model and no renderer is registered. Add `"png":true` to an engine entry to publish PNG alongside SVG. Add `svg_facts` to check ordered labels and box fills or sorted path colors in the exported SVG. An unexpected export error fails the case. |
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

Refresh the upstream evidence, add a direct Markdown page link from each relevant
compatibility matrix row, then run `--check`. The examples index is generated
from the same case descriptions.

## Refreshing the bpmn-js evidence

The BPMN cases use the original BPMN XML files from the
[BPMN consumer](../bpmn-consumer/fixtures/). The runner pins the standalone
bpmn-js 18.31.1 viewer build used by [the recorded Kroki revision](https://github.com/yuzutech/kroki/blob/6ff217b8be329f50d6952c8c49da6285f8c511a0/bpmn/package.json).
Download that package, extract its viewer, and pass the local file and
a Chrome or Chromium executable to the publisher.

```sh
curl -fsSL https://registry.npmjs.org/bpmn-js/-/bpmn-js-18.31.1.tgz -o /tmp/bpmn-js-18.31.1.tgz
tar -xzOf /tmp/bpmn-js-18.31.1.tgz package/dist/bpmn-viewer.production.min.js > /tmp/diagrs-bpmn-viewer-18.31.1.js
uv run --no-project --script tests/compatibility-examples/publish.py --refresh-bpmn /path/to/chrome /tmp/diagrs-bpmn-viewer-18.31.1.js
uv run --no-project --script tests/compatibility-examples/publish.py --verify-bpmn /path/to/chrome /tmp/diagrs-bpmn-viewer-18.31.1.js
```

The runner checks the viewer's SHA-256, imports the XML in a local browser,
and calls `saveSVG`. It retains the SVG element and omits the external
DTD declaration, and normalizes random arrow marker IDs. The [BPMN manifest](../../docs/compatibility/examples/bpmn-js-previews.json)
records the fixture bytes by digest, selected diagrams, browser and host
provenance, SVG digests and the no-DI result. Replay against the recorded
bytes uses the same browser and host font environment. Java PlantUML has
a separate manifest and refresh command. Ordinary generation and `--check`
use both recorded manifests and require neither upstream runtime.

A BPMN case has one preview for its analyzed document. Use
`{"engine":"authored","png":true}` for the first plane, or add `"view"`
with an explicit BPMN diagram ID for the comparison. Use
`{"unavailable":"no-authored-view"}` for the analysis-only BPMN fixture.

## External PlantUML and shape acceptance

The [acceptance catalog](acceptance-cases.json) pins Spring Boot, E-commerce,
Microservices, Client Application and Python ETL. It also defines 45 authored
probes for structural keywords, shorthand and sequence glyphs. The enterprise
graph runs only with `--stress`.

The [local acceptance runner](acceptance.py) uses the same pinned Java oracle
and public diagrs observer as the gallery. It forwards the exact source to both
renderers, uses Java ELK for structural comparisons when it succeeds, and
records a conventional reference and an explicit diagnostic on an ELK failure.
Sequence probes use Java's sequence layout. Missing diagrs images retain
analysis and the render error. The Spring and ETL comparisons run once with all
grants off and once with only bundled libraries enabled.

```sh
# Fetch and verify the external revisions, render the five examples and 45 probes.
uv run --no-project --script tests/compatibility-examples/acceptance.py \
  --jar /path/to/plantuml.jar --cache /tmp/diagrs-source-cache \
  --output /tmp/diagrs-acceptance --fetch --check

# Fetch the enterprise source on the first opt-in run.
uv run --no-project --script tests/compatibility-examples/acceptance.py \
  --jar /path/to/plantuml.jar --cache /tmp/diagrs-source-cache \
  --output /tmp/diagrs-acceptance-stress --fetch --stress --suite external --check
```

Use an empty output directory outside the checkout for each run. Omit
`--fetch` to use only cached sources. A cache entry is named with the pinned
full-file SHA-256 followed by `.puml`. The client block has an independent
SHA-256 and is extracted without changing its bytes. The downloader accesses
the catalog's pinned raw GitHub files only. Both renderers use their normal
offline fixture policies and empty external resource sets for these examples.
Source terms and commit links are recorded in the catalog. Keep these
downloaded inputs, diagrams and full observations local. The checked-in
snapshot contains measured facts and hashes.

Open the output's `index.html` for full-size SVGs, native dimensions,
diagnostics and links to the full family model and presentation observations.
Each pair uses a common fit scale. Enable **Native size** to inspect both
images at 1× in scrollable panes. The analysis status describes parser and
model coverage. The preview status reports whether an image was produced.

To update the presentation of a recorded capture, run the same script with
`--rebuild-html /path/to/capture`. The command verifies its local links and
replaces `index.html` using the recorded reports and existing SVGs.

The [reviewed snapshot](acceptance-baseline.json) records per-run family,
completeness, kinds, focused glyph evidence, membership counts, relations,
diagnostics, style evidence, grants and dimensions. The full local report
retains node identities, parent groups, endpoints, source locations and
requested and resolved resources. The snapshot hashes the complete model and
presentation observations so changes to individual identities, relationships
or styles remain detectable. Java glyph evidence retains qualified names and
identifies source-settings evidence when ELK leaves cluster metadata out.
E-commerce, Microservices and enterprise
use a routing probe for default-stroke orthogonal shafts. Crossings count
proper intersections, excluding contacts and shared endpoints. Shared length
sums the overlap of distinct collinear shafts. Near-parallel length also
includes overlapping projections of parallel segments less than 6 px apart.
Both lengths exclude arrowheads and frame borders. Endpoint
coverage counts the supported bracketed or bare endpoint
pairs explicitly authored with `-->` or `..>`. Counts describe observed SVGs
and partial model coverage, so compare semantic coverage before interpreting
routing counts. Sequence probes compare the rendered head and repeated
footbox with a plain participant.

Use `--suite external` or `--suite shapes` for a smaller replay. With
`--check`, the runner compares selected observations against the reviewed
snapshot using the recorded Java, Graphviz and host platform. Use the same
fonts for exact geometry evidence. After intentional behavior changes,
generate evidence without `--check`, review the local `snapshot.json` and
update the checked-in snapshot alongside the change. Matching Java geometry
is outside the compatibility target.
