# PlantUML input support

[Structural symbols, sequence glyphs and external diagram acceptance](plantuml-shapes.md)

**Component, Sequence, C4 Container, Class, Object, Use Case, Deployment, Activity, State and Timing inputs have partial syntax and analysis support.** The verified scope includes [M3 component input](../../openspec/changes/archive/2026-12-02-render-component-diagrams/proposal.md), [M4 sequence input](../../openspec/changes/archive/2026-12-02-support-plantuml-sequences/proposal.md), [M4a input permissions](../../openspec/changes/archive/2026-12-02-configure-plantuml-input-permissions/proposal.md) [M5 conformance](plantuml-m5.md) and [M6 shared language](#shared-plantuml-language-features). The rows follow the diagram lists on the [PlantUML home page](https://plantuml.com/). The comparison target is [PlantUML 1.2026.2](../../tests/plantuml-baseline/README.md).

Syntax describes the source forms diagrs parses. Analysis describes the facts a caller can query from the resulting family model. A partial status applies to the diagram type as a whole. [Status definitions](README.md#reading-the-stages)

The [HTML gallery](examples/index.html) pairs Java PlantUML and diagrs SVGs for
the same source blocks. The [case pages](examples/README.md) record missing or
partial results and link to the [reference provenance](examples/upstream-previews.json).

## Closing input gaps

The nine UML families and shared language features are the input compatibility target.
Promote an individual construct after checking the unchanged source against pinned Java,
the resulting typed facts and source spans, and recovery of valid siblings. Include a
paired preview when the claim concerns visible presentation. A family stays Partial
while documented input gaps remain.

| Work area | Next coverage | Tracking |
|---|---|---|
| Class | Declaration generics, alternate namespace separators and broader implicit declarations | [Class and ER inventory](plantuml-class-er.md). |
| Creole and sprites | General SVG, additional sprite file types, and text positions without family presenters | [Open task 2.1](../../openspec/changes/support-rich-text-and-plantuml-creole/tasks.md) |
| Sequence and Component | Remaining [sequence forms](#sequence-scope) and structural endpoint resolution | Input backlog by family. See the [compatibility implementation order](../roadmap.md#openspec-implementation-order) for adjacent changes. |
| Object, Use Case and Deployment | Map objects, Object field-row attachment and additional endpoint decorations, shorthand actors and use cases, deployment shapes and implicit endpoints | Input backlog by family; see the structural scope below. |
| Activity, State and Timing | Fork/join and loops, cross-scope state transitions and pseudostates, relative times and messages between different timestamps | Input backlog by family. [Activity rendering](../../openspec/changes/archive/2026-12-02-render-activity-diagrams/proposal.md) covers the already analyzed control flow. |
| Shared language | Inline comments, include selectors/subparts, additional bundled resources, style and skin parameters, pragmas, themes, notes and visibility selectors | Shared input coverage varies by feature. The [style cascade inventory](plantuml-style-cascade.md) records verified package shapes, measured and painted styles, and connector strokes. |
| C4 library usage | Additional library calls, tags and legends through ordinary includes and bounded expansion | Extend the C4 fixture corpus and verify authored call origins. |

The [Files and structured data subset](#files-and-json-scope) also has analysis and rendering pipelines.
Bounded preprocessing needed by supported libraries remains in scope.
General TIM execution and the non-UML types marked Unsupported remain outside
the agreed target.

## UML diagrams

All nine types are targeted for syntax and semantic analysis. A partial cell records the verified subset; the remaining documented input coverage for that type is planned.

| Diagram type | Syntax | Analysis |
|---|---|---|
| [Sequence](#sequence-scope) | Partial | Partial |
| [Use case](#structural-uml-scope) | Partial | Partial |
| [Class](#structural-uml-scope) | Partial | Partial |
| [Information Engineering (ER)](plantuml-class-er.md) | Partial | Partial, through the Class model |
| [Object](#structural-uml-scope) | Partial | Partial |
| [Activity (including legacy syntax)](#behavioral-uml-scope) | Partial | Partial |
| [Component](#component-scope) | Partial | Partial |
| [Deployment](#structural-uml-scope) | Partial | Partial |
| [State](#behavioral-uml-scope) | Partial | Partial |
| [Timing](#behavioral-uml-scope) | Partial | Partial |

All nine UML families have SVG and PNG pipelines for the supported subsets.
Component, Class, Object, Use Case, Deployment and State default to portable
Graphviz on hosts that bundle it, including nested graphs. ELK is available
by explicit selection for these families. [State layout evidence](plantuml-state-graphviz.md)

Timing uses
a shared time axis with separate lifeline bands. The
[native CLI](../../crates/apps/diagrs-cli/README.md), PlantUML shim and
[browser package](../../crates/bindings/wasm/README.md) use the same presenters.
The [remaining UML change](../../openspec/changes/archive/2026-12-02-render-remaining-uml-families/proposal.md)
records the case scope. [Structural layout profile and host evidence](plantuml-classic-layout.md)

The conventional layout follow-up qualifies mixed-axis rank constraints,
disconnected Class packing, orthogonal routing and caption-aware actor
attachments. [Fixture scope and limitations](plantuml-classic-layout.md#plantuml-layout-fidelity-follow-up)

## Structural UML scope

The [M7p change](../../openspec/changes/archive/2026-12-02-lower-plantuml-structural-uml/proposal.md)
uses the pinned Java oracle for input acceptance. Java labels the Class and Object
fixtures `CLASS` and the Use Case and Deployment fixtures `DESCRIPTION`.
Diagrs reports four distinct model families. The [analysis-only consumer tests](../../tests/pipeline-consumer/tests/plantuml_structural_uml.rs)
compare the four projections against independently built [M7m models and facts](../../tests/pipeline-consumer/fixtures/m7m/README.md)
and verify the authored UTF-8 byte ranges of syntax and facts.

| Type | Verified subset | Open input gaps |
|---|---|---|
| Class | Explicit classes, interfaces, `abstract` / `abstract class` and `enum` declarations, aliases, and bare enum literals. Typed fields and operation signatures include arrays, nested generics and ordered parameters. The subset includes inheritance, realization, composition, aggregation and labeled associations with quoted endpoint multiplicities. Named brace-delimited packages can nest and reopen within the same scope. The structural follow-up adds Class section rules, free-form member rows, scoped endpoints and inline inheritance. [Class and ER inventory](plantuml-class-er.md) · [Class compartments and signatures](examples/class-details.md) · [Nested Class packages](examples/class-packages.md) · [Class connector styles](plantuml-style-cascade.md) · [Structural input follow-up](plantuml-structural-input.md) · [Residual classifier syntax](plantuml-class-object-syntax.md) · [Class dispatch and mixed shapes](plantuml-class-dispatch.md) | Decorated enum literals, declaration generics, typed parameter defaults, alternate namespace separators, compound endpoint decorations and broader implicit classifiers. A bodyless interface declaration without an inheritance clause follows component detection. |
| Information Engineering | Entity bodies, ordered and mandatory fields, field stereotypes, separators, and solid or dotted crow’s-foot connectors with typed cardinalities. [Class and ER inventory](plantuml-class-er.md) | Other ER dialects and additional Entity compartment styles. |
| Object | Explicit objects, aliases, nested packages, named and free-form field rows, scoped and member-qualified link endpoints, and labeled solid links, aggregation and composition with quoted end labels and optional navigation arrows. [Object instances and fields](examples/m7p-object.md) · [Object connector styles](plantuml-style-cascade.md) · [Structural input follow-up](plantuml-structural-input.md) · [Object endpoint syntax](plantuml-class-object-syntax.md) | Field-row attachment, JSON objects, implicit objects, and additional endpoint decorations. Maps and the verified mixes with Object instances use the Class model. [Class dispatch and mixed shapes](plantuml-class-dispatch.md) |
| Use Case | Actors, explicit use cases, nested brace-delimited rectangle boundaries, actor associations and directed `<<include>>` / `<<extend>>` relations. Text after the relation marker is the semantic label. [Use Case actors and system boundary](examples/m7p-use-case.md) · [Use Case connector styles](plantuml-style-cascade.md) | Shorthand and implicit declarations, flat rectangles, actor generalization and additional endpoint decorations. Actor-only input is ambiguous with Sequence. |
| Deployment | Explicit nodes and artifacts, nested nodes, resolved artifact connections across boundaries, direction and labels. [Deployment nodes and artifacts](examples/m7p-deployment.md) · [Deployment connector styles](plantuml-style-cascade.md) | Additional deployment shapes, implicit endpoints, additional endpoint decorations and mixed inventories with other diagram types. |

Against Java PlantUML 1.2026.2, Entity compartments with a required field
reserve one marker gutter for plain and styled rows. Compartments without
required fields have no required-marker gutter. Class legends made of Creole
tables use natural line widths when no width limit applies. Cell alignment and
line breaks remain effective. Diagrs retains its authored legend `MaximumWidth`
wrapping, which the pinned Java legend probe leaves unconstrained.
[Class composition fixture](../../tests/pipeline-consumer/fixtures/compatibility/composition/class.puml) · [Measured row and table checks](../../tests/pipeline-consumer/tests/uml_render.rs)

In [`expand-plantuml-class-input`](../../openspec/changes/archive/2026-12-02-expand-plantuml-class-input/proposal.md),
Java 1.2026.2 accepts all three [classifier and recovery blocks](../../tests/plantuml-baseline/cases/class-details/expected.json).
The [graphics-free consumer checks](../../tests/pipeline-consumer/tests/plantuml_structural_uml.rs)
compare direct queries and v2 payloads with the reviewed facts and UTF-8 source
ranges. Generic parameters stay typed. The structural input follow-up preserves
the quoted parameter defaults as display rows in both the abstract class and
the interface declared before the first class. The
[mixed fixture](../../tests/plantuml-baseline/cases/m7p-mixed/input.puml)
now exposes `Options`, `One` and `Two` while retaining the implicit-endpoint
diagnostic and the seven block identities and ranges. The consumer also checks
include and invocation origins. Portable inspection v2 exposes
typed syntax and the structural UML model extension. In v1, structural UML
commands appear as recovery entries with text and origins, and model data is null.
The paired cases check class compartments and relationship endings, named
objects and fields, actor glyphs and system boundaries, and artifact
connectors across deployment nodes. The gallery gives priority to the Java
ELK output where the pinned renderer produces a valid alternate.

Run the [pinned Java oracle](../../tests/plantuml-baseline/README.md#structural-uml)
and `cargo test --locked -p pipeline-consumer --no-default-features --test plantuml_structural_uml`
to reproduce these checks.

## Behavioral UML scope

The behavioral models are available to analysis-only Rust consumers. The
native CLI and browser expose typed AST and model data in inspection v2.
The [pinned Java oracle](../../tests/plantuml-baseline/README.md)
checks fixture acceptance. The [consumer tests](../../tests/pipeline-consumer/tests/behavioral.rs)
compare authored semantic expectations, source origins and independent model projections.

| Type | Verified subset | Open input gaps |
|---|---|---|
| Activity | Current `start`, `:action;`, `if/then/else/endif` and `stop`; legacy `(*)` and chained arrows to quoted actions, with labeled branches and a merge. [Activity connector styles](plantuml-style-cascade.md) · [Equivalent flows](../../tests/plantuml-baseline/cases/activity-flow/expected.json) · [Multiline actions, images, links and rich guards](examples/creole-activity.md) | Fork/join and split, loops and break, switch/elseif, goto and labels, early termination, swimlanes and groups, connector nodes, additional action styles, and additional annotation forms. Legacy open gaps include aliases, explicit named sources, synchronization bars, and directional arrows. [Current guide](https://plantuml.com/activity-diagram-beta) · [Legacy guide](https://plantuml.com/activity-diagram-legacy) |
| State | Simple and composite declarations in both alias orders. Same-scope transitions bind to aliases and retain ordered event, guard and action fields, including with implicit states and initial/final endpoints. Ordered description rows and directional transitions are supported within State blocks. Empty simple states have a lower compartment and divider by default in conventional Graphviz and authored ELK, and honor the last empty-description visibility command. [Alias orders](../../tests/plantuml-baseline/cases/state-alias-orders/expected.json) · [Residual State evidence](plantuml-state-input.md) · [Composite State transitions](examples/state-transitions.md) · [Node and transition notes](plantuml-state-graphviz.md) | Cross-scope references and concurrent regions, history/choice/fork/join pseudostates, entry/exit points, pins and expansion nodes, additional arrow and description-owner forms, other note variants, frames and JSON data. [State guide](https://plantuml.com/state-diagram) |
| Timing | Robust and concise lifelines, explicit nonnegative integer timestamps, named changes and same-time messages. Events sort by timestamp and preserve authored order at a shared time. [Timing changes and messages](examples/timing-events.md) | Relative, negative, decimal and date times, anchors and participant-oriented time, clock/binary/analog lifelines, hidden or compound states, messages with different endpoint times, signal annotations, constraints, highlighted periods, authored scaling, time axis controls and additional presentation constructs. [Timing guide](https://plantuml.com/timing-diagram) |

Pinned Java accepts both State alias orders and displays the same labels.
The [analysis tests](../../tests/pipeline-consumer/tests/behavioral.rs) check
typed endpoints in root and nested scopes, authored declaration and transition
spans, and portable AST and model inspection v2. They also distinguish a State
declaration using the alias `is` from a Timing command such as `state is as`. The
[render test](../../tests/pipeline-consumer/tests/uml_render.rs) checks the
displayed labels. Bare, missing, unclosed and embedded-quote alias-first labels
produce located diagnostics and leave the following valid block available.
An alias-first label can end with a literal backslash before its closing quote.
[Malformed alias fixture](../../tests/plantuml-baseline/cases/state-alias-recovery/expected.json)

Java also accepts the Activity `fork`, `fork again` and `end fork` commands.
Parallel flow semantics and presentation remain deferred.
[Mixed behavioral fixture](../../tests/plantuml-baseline/cases/m8-mixed/expected.json)

Activity exports SVG and PNG through the `activity` layout in the diagrs CLI,
PlantUML shim and browser. The [styled decision](examples/activity-style.md)
exercises terminal glyphs, actions, labeled branches, and a merge. It verifies
the authored action fill, text and border, diamond fill and arrow color.
Java 1.2026.2 paints the reference's action borders and arrows with its default
dark stroke. The authored `bar` style has no glyph in this flow.
The [mixed sequence and Activity example](examples/mixed-sequence-activity.md)
exercises rendering each block independently. Both examples are paired with
the Java SVG at a common scale in the [gallery](examples/index.html).
The styled SVGs have the same rounded native width (210 px). Diagrs uses
285 px of height versus Java's 255 px, with room for guards below the split.
The mixed Activity previews have nearly identical dimensions (133 × 136 px
for diagrs and 133 × 137 px for Java).
The [Activity renderer tests](../../tests/pipeline-consumer/tests/activity_render.rs)
also cover equivalent legacy geometry, scene-to-source lookup and recovery
around an unsupported fork. The browser reports partial status with the
surviving artifact and its diagnostics. State and Timing use the same SVG and PNG entry points.

The [mixed fixture](../../tests/plantuml-baseline/cases/m8-mixed/expected.json)
checks recognition of State boundary arrows, Activity, Timing, a sequence with
activations, and bracketed component references. Its fork and relative time
remain located recovery diagnostics. Timing events after an unsupported time
are skipped until a new explicit timestamp establishes the time.

## Non-UML diagrams

| Diagram type | Syntax | Analysis |
|---|---|---|
| [C4 container](#c4-container-scope) | Partial | Partial |
| [JSON](#files-and-json-scope) | Partial | Partial |
| [YAML](#files-and-json-scope) | Partial | Partial |
| EBNF | Unsupported | Unsupported |
| Regex | Unsupported | Unsupported |
| Network (nwdiag) | Unsupported | Unsupported |
| Salt (wireframe) | Unsupported | Unsupported |
| ArchiMate | Unsupported | Unsupported |
| SDL | Unsupported | Unsupported |
| Ditaa | Unsupported | Unsupported |
| Gantt | Unsupported | Unsupported |
| Chronology | Unsupported | Unsupported |
| MindMap | Unsupported | Unsupported |
| WBS | Unsupported | Unsupported |
| Mathematics (AsciiMath / JLaTeXMath) | Unsupported | Unsupported |
| Information Engineering | Unsupported | Unsupported |
| Entity Relationship (Chen notation) | Unsupported | Unsupported |
| Chart | Unsupported | Unsupported |
| [Files (file tree)](#files-and-json-scope) | Partial | Partial |

## Files and JSON scope

| Type | Verified subset | Open input gaps |
|---|---|---|
| Files | A slash-prefixed path per line. A trailing slash declares a directory. Directories merge by parent and name in first appearance order. Each file declaration has its own identity and authored segment location. Paths are literal diagram data. | Files notes and label markup. |
| JSON | Strict JSON objects and arrays at the root, ordered members and items, typed scalars and empty containers. Repeated keys keep distinct occurrences. Number values retain their authored token and key/value locations use UTF-8 bytes. Nesting is limited to 128 value levels. Supports the row highlights described below. | Wildcard highlights, additional styles and preprocessing. |
| YAML | `@startyaml` with `@endyaml` or a physical `@enduml`, optionally followed by a redundant `@endyaml` after blank lines or line comments. A single mapping or sequence supports block and flow collections, scalar keys, YAML 1.2 Core Schema scalars and UTF-8 byte ranges. Block data also accepts standalone bare `%` values and bracket-prefixed text in keys and list items. Keys and items retain authored order, including repeated keys. Quoted and block scalars retain decoded text. Values are limited to 128 levels and the configured input byte budget. Supports the row highlights described below. | Anchors, aliases, tags, complex keys, multiple documents, preprocessing, wildcard highlights and additional style commands. |

The facade's typed models are available in graphics-free builds. Portable v2
adds model payloads for both families. V1 retains the block envelope and
diagnostics with null data. Files uses its original outline presentation.
JSON and YAML share measured tables with one row per key or array item and a
connector from each collection-valued row to its own table. The native CLI,
PlantUML shim and browser pipeline export the scene as SVG or PNG.

JSON displays decoded string content, checkbox markers for booleans and a
null marker. YAML displays booleans and null as text, as in Java PlantUML.
Inspection distinguishes null from the string `"null"` in both dialects.
Empty mappings and sequences retain their distinct model kinds and receive
compact tables. Java's YAML renderer can display inline empty collections as
text in some positions. The adapter parses them as collections and renders
their table links consistently. Layout and text wrapping can differ from the
pinned renderer.

The paired examples cover [interleaved paths](examples/data-interleaved.md),
[nested JSON](examples/data-nested.md), [a root array](examples/data-array.md),
[JSON recovery](examples/data-recovery.md), [nested YAML](examples/data-yaml-nested.md)
and [YAML recovery](examples/data-yaml-recovery.md). The shim accepts mixed
sequence, YAML, JSON and Files pipe input in source order. The YAML body
retains comments, quoting, backslashes and indented block scalar content for
the parser. Invalid data produces a located diagnostic and valid siblings
can still render. The pinned Java syntax mode can classify an invalid data
body by dialect while rendering an error card.

The pinned PlantUML 1.2026.2 process comparison exercises SVG labels and
decodes PNG frames for [bare percent](../../tests/plantuml-yaml/percent.puml),
[bracket-prefixed text](../../tests/plantuml-yaml/bracket-key.puml),
[legacy close and UML sibling](../../tests/plantuml-yaml/legacy-terminator.puml),
[standard flow](../../tests/plantuml-yaml/strict-flow.puml) and an
[indented literal marker](../../tests/plantuml-yaml/literal-close.puml).
The bracket extension covers plain labels without quote characters or nested
collection delimiters. The suffix starts with text, which can include internal
punctuation. A flow separator, closing delimiter or mapping colon immediately
after the bracket remains on the standard YAML path.
The Rust inspection tests check CRLF input, UTF-8 key and value spans, exact
quoted and block scalar content, and malformed sibling recovery. Diagrs
keeps flow maps structured and displays block scalar text. Java can display
an inline map as text and omit the indented literal body from the table.

The 305-input regression replay gained exactly four successful YAML inputs
under each profile. The default profile went from 282 to 286 successes, the
two-grant portal profile from 297 to 301, and the five-grant C4-capable portal
profile from 298 to 302. All previously successful SVGs stayed byte-identical,
including the C4 case in the five-grant profile. Ordered 32-input chunks and the
full batch matched the singleton SVG sequence and aggregate exit status.

### JSON and YAML row highlights

Column-zero `#highlight` directives address rows by case-sensitive key or
zero-based decimal index, with `/` between path segments. Straight double
quotes, curly double quotes and guillemets can delimit a segment with spaces
and punctuation. A slash remains a separator
inside quotes, trailing separators are ignored, and backslashes are literal.
Pinned Java 1.2026.2 paints matching rows lime (`#CCFF02`) and
uses the first directive when several target the same row. Unmatched paths
leave the table unchanged.

Authored `node highlight` styles can override the solid background and value ink.
`node header highlight` can set key ink. A directive with `<<name>>` can select
a matching `.name` style, with stereotype precedence over the unqualified
rule. The verified color syntax includes eight-digit RGBA hex. Table
separators retain their own line style, including solid separator colors in
YAML. YAML highlight styles use a
column-zero `<style>` block before the data payload.

The [synthetic fixtures](../../tests/plantuml-data-highlights) cover the default
palette, nested mappings, root and nested arrays, quoted keys, unused styles
and translucent paint in the pinned SVG and PNG comparison. The pipeline
tests compare typed payloads, authored byte spans and view occurrences with a
same-length unhighlighted control. The 305-input replay retained all
287 default, 302 two-grant and 303 five-grant successes with ordered singleton
and batch parity. Three YAML renderings changed, with three, two and one
highlighted rows. The fourth restored YAML input and other successful SVGs
remained byte-identical.

## Sequence scope

| Input | Verified syntax, analysis and rendering |
|---|---|
| Message-only block | Named endpoints introduce implicit participants. The AST retains the arrow token and its expanded byte range. The model exposes the sender, receiver, label and authored command origin. [Message-only example](examples/sequence-message.md) |
| Declarations and alternatives | Plain participant names and declared aliases resolve to one identity per block. The AST records `alt`, `else` and `end`; branch queries return direct events in source order. The fixture verifies Cyrillic labels, source ranges and identity reuse across both branches. [Alternative branches example](examples/sequence-branches.md) |
| Participant redeclarations | Redeclaring the same code or alias moves that participant in display order and reassigns its box membership. The original identity, declaration origin, glyph and label are retained. The model and portable inspection v2 expose the display permutation independently of participant IDs and existing message endpoints. [Repeated alias example](sequence-input-examples/README.md) |
| Participant boxes | `box` accepts both `end box` and `endbox`. The model and portable inspection v2 expose authored parent IDs, direct members and opening and closing origins. Teoz frames contain their children and descendant lanes. Conventional frames cover each contiguous run of direct members. Each box can carry its own fill. An extra close is a located error in both renderers. Diagrs also diagnoses a box left open at the end of the block, which Java closes implicitly. [Paired box examples](sequence-input-examples/README.md) |
| Dividers | `== … ==` and `=== … ===` add typed, source-linked events between messages without consuming a message number or splitting an activation. The triple form passes the extra equals signs to Creole as part of the label. The AST and model expose the authored label, and the renderer places a divider row in either mode. A divider requires a participant in the block. [Paired divider examples](sequence-input-examples/README.md) |
| Participant kinds | `participant`, `actor`, `boundary`, `control`, `entity`, `database`, `collections` and `queue` preserve their declared kind and alias in the sequence model. Implicit participants use the ordinary participant kind. [Declaration and rendering tests](../../tests/pipeline-consumer/tests/sequence_render.rs) |
| Optional fragments | The AST identifies `opt` and the model preserves its condition, ordered branch events and closing source location. The project pipeline verifies the warning message between the parser self-messages and the next `alt`. [Project pipeline](examples/project-puml-pipeline.md) |
| Message numbering | `autonumber` supports default, scalar and hierarchical starts, explicit steps, decimal digit masks with affixes and Creole, `stop`, `resume` with optional step and format, and `inc` with an optional component letter. Dotted counters use the oracle's bold component rendering. Numbering advances in source order, including returns, and is measured with the label. Internal message labels can render `%autonumber%`. Typed labels and origins retain the authored content. [Synthetic syntax cases](../../tests/pipeline-consumer/fixtures/compatibility/sequence-syntax.puml) |
| Combined fragments | `alt`, `opt`, `loop`, `group`, `par`, `par2`, `break`, `critical` and `partition` preserve fragment kinds, ordered branches and closing origins. The fixtures cover `else` and `also`, title and guard forms including nested brackets, and separate tab and branch fills. Framed operators use local, nested bounds. Classic `par2` places branches concurrently without a visible frame. Sibling Teoz fragments prefixed with `&` share a start row. [Synthetic checkpoint](../../tests/pipeline-consumer/fixtures/compatibility/sequence-batch.puml) · [Layout tests](../../tests/pipeline-consumer/tests/sequence_render.rs) |
| Sequence arrows | Solid and dashed arrows include extended shafts, leftward and rightward forms, doubled and half heads, bidirectional heads, inclinations on named non-self arrows, and circle and cross decorations. Bracketed, bare and short external messages preserve sides without adding participants. Inline aliases resolve to one participant identity. [Synthetic syntax cases](../../tests/pipeline-consumer/fixtures/compatibility/sequence-syntax.puml) |
| Lifetimes | Explicit `activate` / `deactivate`, shorthand `A++` / `A--`, implicit `deactivate`, and `autoactivate on/off` preserve activation rows. Inline `++`, `--`, `++--` and `--++` preserve effect order. External inline changes apply to the sole participant. `create` and `**` place a participant head on the creation message and `destroy` and `!!` end its lifeline. [Synthetic syntax cases](../../tests/pipeline-consumer/fixtures/compatibility/sequence-syntax.puml) · [Portable inspection tests](../../tests/pipeline-consumer/tests/portable_inspection.rs) |
| Delays and return shorthand | ASCII and Unicode ellipses reserve a pause, split active bars and accept styled captions. Ordinary `return` creates a dashed message toward the latest active caller and closes that call's activation. When there is no active call, the latest internal message supplies the reversed endpoints. An `else` boundary clears that fallback. Opaque CSS color names and three- or six-digit hexadecimal return colors paint the shaft and arrowhead. With a simple bracketed call color, an uncolored return inherits that color. Internal `& return` joins the prior message in the same Teoz branch. Classic and returns after positioned notes or delays use separate rows. External and concurrent return combinations remain partial. [Delays and returns](examples/creole-delay-return.md) · [Colored and parallel returns](examples/creole-colored-returns.md) |
| Teoz parallel messages | `!pragma teoz true` and the `&` marker have source ranges in the AST. The model records the preceding message and its same-branch parallel messages in source order. Both upstream cases verify two groups and three activation intervals. [Teoz #656](examples/sequence-teoz-0006.md) · [Modified #656](examples/sequence-teoz-0008.md) |
| Compact multiline message notes | `noteleft` and `noteright` retain the note body, source origins, preceding event attachment and optional color. Both `endnote` and `end note` close the note. Malformed forms produce located diagnostics and valid siblings still render. [Pinned Java comparison](plantuml-sequence-statement-gaps.md) |
| Colored multiline notes with `!!!` | Side notes keep visible delimiters, literal payloads and authored origins across lines and comment splices. The renderer retains the note fill and placement. [Framing and note evidence](plantuml-framing.md) |
| Recovery | A Java-rejected command remains a located diagnostic on a partial sequence block. The preceding participant and sibling blocks are queryable. [Partial sequence example](examples/invalid-sequence.md) · [Analysis tests](../../tests/pipeline-consumer/tests/sequence.rs) |

The sequence renderer draws a distinct head and matching footbox for each of
the eight participant kinds when footboxes are visible.
[Glyph layout and verification](../../crates/layouts/sequence/README.md#participant-heads-and-footboxes)

The [external arrow example](examples/sequence-external.md) shows both diagram
boundaries and verifies label clearance for nested activations.

The built-in renderer fits framed operators to their branch contents.
The unchanged project pipeline verifies four frame spans against pinned Java,
including the narrower optional warning. Nested frames, long guards, attached
notes, self-calls and external endpoints are covered by layout tests.
[Pipeline evidence](examples/project-puml-pipeline.md) · [Layout verification](../../crates/layouts/sequence/README.md)

The `complete-plantuml-classifier-and-fragment-presentation` change matches
the tested Java PlantUML 1.2026.2 defaults for bold fragment operators and
guards, transparent frame bodies, and 1.5 px foreground outlines and operator
tabs. Authored frame and branch fills sit behind messages and activation bars.
Guards use their authored lines and can widen their frames.

PlantUML message labels use natural line widths, including on self-messages.
Authored line breaks and `maxMessageSize` remain effective. Between participants
the renderer can use the full span across idle lifelines and reserves a clear
interval where an intermediate activation obstructs the label. Self-call
labels and compact loops reserve independent extents around active bars.
Participant heads, footboxes and delay captions center multiline content by
default. Multiline message, divider, box, guard and note content retains its
left-aligned default and honors supported authored alignment. Ordinary side
notes use their authored attachment without drawing a connector. Message notes
can share their message row with clearance for the note body.
Exact lane gaps, note positions and font metrics can differ from Java. Mermaid
retains its existing width and presentation defaults.
[Sequence composition fixture](../../tests/pipeline-consumer/fixtures/compatibility/composition/sequence.puml) · [Text and note checks](../../tests/pipeline-consumer/tests/attached_notes.rs)
[Sequence placement and scene checks](../../tests/pipeline-consumer/tests/sequence_render.rs)

The supported number formats cover integer masks with required and optional digits, grouping, zero fractional padding, percent and per-mille multipliers, and literal affixes. Scientific notation, custom negative subpatterns and currency formatting remain outside the verified formats. The pinned release rejects the malformed format `"0#"`. Resuming an uninitialized counter produces an error in the oracle once a message consumes it.

The pinned Teoz renderer crashes on the two-branch `par2` probe. Layout collision handling for complex concurrent branches remains partial. Other open forms include multicast arrows, message and endpoint anchors, explicit participant order and general dynamic recreation. [Connector stroke coverage](plantuml-style-cascade.md) records the verified Sequence forms. [Annotations](../../openspec/changes/complete-plantuml-annotations/proposal.md) owns
`note across`, note terminators, side notes with bare targets and note bodies
with bang-prefixed text. [Bounded preprocessing](../../openspec/changes/archive/2026-12-03-complete-plantuml-library-preprocessing/proposal.md)
owns legacy directives and bundled resources. The verified map declarations
with entry and connector arrows select Class. [Class dispatch and mixed shapes](plantuml-class-dispatch.md)
The generic `@end` terminator belongs to document framing. Commands outside the supported subset can leave a partial model with located diagnostics. [Consumer tests and reproduction](../../tests/pipeline-consumer/README.md#plantuml-sequence-analysis-m4)

## Shared PlantUML language features

M6 (`complete-plantuml-shared-features`) extends the component and sequence frontends against the pinned Java PlantUML 1.2026.2 oracle. The matrix follows the [PlantUML language guide](https://plantuml.com/guide). The executable cases below exercise unchanged inputs through the public analysis and export APIs.

| Feature | Input support | Verified scope and limits |
|---|---|---|
| Diagram delimiters and multiple blocks | Supported | Explicit and named `@startuml` frames expose authored spans. `@end` and `@endyml` close UML frames and allow a redundant canonical `@enduml`. Standalone data keeps its own delimiters. [Framing and note evidence](plantuml-framing.md) · [Three independent blocks](examples/m6-mixed-blocks.md) · [Sequence blocks](examples/multi-block.md) |
| Mixed component and sequence blocks | Supported | The public API returns typed inventories and preserves the valid siblings of a malformed block. [Mixed-family recovery](examples/m6-mixed-blocks.md) · [Mixed-family example](examples/mixed-component-sequence.md) |
| [Comments](../../openspec/changes/archive/2026-12-03-complete-plantuml-comments/proposal.md) | Supported for the verified UML inventory | Java 1.2026.2 line, edge and multiline rules and ASCII-tag splices apply to UML commands and included source. Ordinary quoted markers survive. Special splices also run inside quoted text. Rust inspection retains disjoint UTF-8 fragments across splices and continuations. Portable AST and model inspection keep block-local diagnostics and valid siblings. [Split commands](examples/comments-split.md) · [Lexical boundaries](examples/comments-boundaries.md) · [Block boundaries and comments](examples/m6-mixed-blocks.md) · [Comment origins](examples/block-comments.md) · [Inventory and limits](../../openspec/changes/archive/2026-12-03-complete-plantuml-comments/design.md#pinned-inventory) |
| [Local file includes](../../openspec/changes/archive/2026-12-02-complete-plantuml-include-selection/proposal.md) | Partial | Relative targets resolve from the current source, including procedure bodies. Expansion preserves include, invocation and definition sites. Zero-based and named UML block selectors and local subparts preserve original byte ranges. The PlantUML shim matches pinned Java by expanding the first local block even with a suffix. Native diagrs honors the selector. Local repetition follows the pinned executable. [Selection inventory and evidence](plantuml-include-selection.md) · [Local include](examples/local-include.md) · [Nested includes](examples/nested-includes.md) · [Procedure include test](../../tests/pipeline-consumer/tests/plantuml_shared.rs) · [Denied include](examples/local-include-denied.md) |
| [Standard-library includes and macro expansion](../../openspec/changes/complete-plantuml-themes-and-stdlib/proposal.md) | Partial | Three pinned C4 resources execute the bounded calls with independent grants. Other bundled libraries can be supplied by a caller resolver. [C4 example](examples/c4-container.md) · [Denied library](examples/c4-include-denied.md) · [Denied macros](examples/c4-macros-denied.md) · [M5 evidence](plantuml-m5.md#the-c4-change-measured-against-m4a) |
| [Other standard-library resources](../../openspec/changes/complete-plantuml-themes-and-stdlib/proposal.md) | Partial | The pinned Toy theme and the Cerulean default style snapshot ship alongside C4. The rest of the upstream resource catalog requires a supplied resolver and compatible source syntax. [Bundled component theme](examples/m6-shared-component.md) |
| [URL resources](../../openspec/changes/archive/2026-12-03-complete-plantuml-url-resources/proposal.md) | Supported for the verified HTTP(S) text inventory | Native CLI and shim require an explicit URL grant and allowed origins. Browser async calls use per-call origins and refuse redirects. Offline resolvers can continue supplying snapshots. Canonical identities preserve relative child resolution and authored include chains. [Loopback inventory and evidence](plantuml-url-resources.md) · [Offline snapshot](examples/m6-url-include.md) |
| [Macros and procedures](../../openspec/changes/archive/2026-12-03-complete-plantuml-library-preprocessing/proposal.md) | Partial | Literal positional and named arguments, literal defaults, nested calls, and single-line object-like and parameterized legacy definitions expand with provenance under the macro grant. [Library preprocessing inventory](plantuml-library-preprocessing.md) · [Nested include and call](examples/nested-includes.md) · [Local procedure](examples/local-person.md) |
| [Bounded TIM expressions, functions, conditions and loops](../../openspec/changes/archive/2026-12-03-complete-plantuml-library-preprocessing/proposal.md) | Partial | Scalar declarations and interpolation, block and inline return functions, conditional branches, while loops, and foreach over flat scalar arrays execute under the corresponding independent grants and request budget. See the [TIM inventory](#bounded-tim-inventory) for supported operations. [Local theme program](examples/m6-local-theme.md) · [Unsupported built-in recovery](examples/m6-bounded-tim.md) · [C4 example](examples/c4-container.md) |
| [Structural stereotypes](plantuml-visibility-and-groups.md) | Partial | Authored roles stay available to Component queries and Class, Object, Use Case and Deployment syntax inspection. Global and exact stereotype portion rules filter rendered labels. Object also applies alias and `object` portion selectors. See the [selector inventory and limits](plantuml-visibility-and-groups.md#scope-by-family). |
| Named inline fills | Supported | Component and sequence participant fills resolve the pinned oracle RGB values for `Application` (`#C2F0FF`), `Business` (`#FFFFCC`), `Implementation` (`#FFE0E0`), `Motivation` (`#CCCCFF`), `Physical` (`#97FF97`), `Strategy` (`#F8E7C0`) and `Technology` (`#C9FFC9`). The inline fill pipeline also handles the existing opaque CSS colors and hexadecimal forms. [Oracle RGB regression](../../crates/apps/diagrs-cli/tests/compatibility_modes.rs) |
| [Style blocks and precedence](plantuml-style-cascade.md) | Partial | Root, diagram, element and stereotype selectors resolve each property. The tested ordinary and legacy rules follow source order, stereotype rules carry higher priority, and inline colors override their own channels. The inventory records which measured and painted properties are consumed. [Pinned comparison](../../tests/plantuml-style-cascade/README.md) |
| Pragmas | Partial | `!pragma layout <name>` retains the last engine request with its origin. `!pragma teoz true` controls parallel sequence events. Other pragmas can produce coverage diagnostics. [Structural layout engines](plantuml-classic-layout.md) · [Component ELK](examples/component-layout.md) · [Sequence Teoz](examples/sequence-teoz-0008.md) · [Incomplete pragma](examples/invalid-pragma.md) |
| [Diagrs layout comments](plantuml-tala.md) | Supported for the native Component profile | The diagram header selector and Java layout pragma retain separate authored spans. TALA reads package-local proximity, direction and fixed-position hints. Verified with the pinned Java oracle, explicit ELK and Rust DOT controls, and mixed native CLI batches. |
| [Skin parameters](plantuml-style-cascade.md) | Partial | Scoped and flat parameters resolve colors, font metrics and connector strokes for the inventoried hosts. `packageStyle` selects the tested Class and Component enclosures. Structural `wrapWidth` and Sequence `maxMessageSize` affect text measurement. The inventory includes probes for package contours, annotation spacing, canvas gradients and scoped decoration. Component DESCRIPTION blocks apply the active `componentStyle` when creating a component. [Component presentation and inline Node colors](plantuml-component-style-gaps.md) · [Package frame](examples/project-puml-architecture.md) |
| [Connector strokes by family](plantuml-style-cascade.md#disposition-by-property) | Partial | Component, Class, Object, Deployment, Use Case, State, Activity, Sequence and Timing follow their tested delimiter and style precedence. The shared scene carries width, color and dash geometry through SVG and PNG. Hidden structural links still constrain placement. [Styled arrows and negative controls](../../tests/plantuml-style-cascade/README.md) |
| [Themes](../../openspec/changes/complete-plantuml-themes-and-stdlib/proposal.md) | Partial | Toy and Cerulean resolve with the bundled-library grant. Cerulean supplies the pinned Java defaults for note gradients, title fill and structural arrow color and width. Authored component styles still override individual properties. Diagrs accepts `BorderColor` in authored style blocks, while pinned Java ELK retains its theme border in the tested case. Cerulean uses a pre-expanded snapshot, so its upstream TIM customization variables and helpers are outside this subset. Caller-resolved local and HTTP(S) themes run under the same grants and bounded TIM runtime as includes. [Toy theme with overrides](examples/m6-shared-sequence.md) · [Local theme](examples/m6-local-theme.md) · [Cerulean provenance](../../crates/notations/plantuml/stdlib/themes/README.md#cerulean) · [Grant and rendering test](../../tests/pipeline-consumer/tests/attached_notes.rs) |
| [Document annotations and notes](plantuml-annotations.md) | Partial | Titles, captions, headers, footers and legends work across the nine UML families. Sequence supports inline and multiline notes across participants, bare participant side notes and colored message notes. The typed structural and behavioral presenters retain annotation origins and use family-local targets for classifiers, members, relationships, Activity nodes and Timing lifelines. Ordinary notes use a folded outline in SVG and PNG. Class and Object single-target callouts extend that outline into a tapered pointer. [Folded note examples](plantuml-folded-notes.md) [Placement examples](examples/annotations-placement.md) · [Band and behavioral examples](examples/annotations-bands.md) · [Structural note callouts](plantuml-note-callouts.md) · [Package headers and structural notes](plantuml-structural-annotations.md) |
| [Sprite declarations](../../openspec/changes/complete-plantuml-sprite-resources/proposal.md) | Partial | Simple, packed and compressed grayscale definitions, palette color and bounded inline SVG. Granted relative file sprites use bounded local raster and SVG snapshots. The file lookup uses the declaration’s authored document. Rich inline references support scaling and grayscale tinting. Simple static WebP has paired VP8 evidence. Archive entries, extended or lossless WebP and general SVG remain outside this subset. [Sprite and reference](examples/m6-local-theme.md) · [File sprites](examples/creole-file-sprites.md) · [Creole inventory](plantuml-creole.md) |
| [Visibility, grouping and orientation](plantuml-visibility-and-groups.md) | Partial | Structural alias, wildcard, stereotype and `@unlinked` selectors filter occurrences while preserving typed identities. Class method portions hide or restore measured operation rows in source order while preserving typed and portable method facts. Sibling `together` groups carry authored containment into layout. The checkout Use Case fixture defaults to vertical placement and honors explicit left-to-right layout with unchanged semantic and routed arrows. Sequence boxes retain authored participant membership and apply footbox, stereotype and unlinked visibility. See the [executable acceptance cases and limits](plantuml-visibility-and-groups.md). |
| [Creole text formatting and hyperlinks](../../openspec/changes/support-rich-text-and-plantuml-creole/tasks.md) | Partial | Source-linked rich documents in supported component and sequence labels, annotations and standalone Creole blocks. Both exporters use positioned text, decorations and authorized PNG, JPEG, GIF, and bounded SVG shape snapshots. SVG preserves normal paint on linked cards and assembles inline HTTPS link hit areas from measured fragments. [Inventory and limits](plantuml-creole.md) · [HTML and print gallery](examples/index.html#creole-mixed) |
| Runtime permissions for input effects | Supported | All seven grants are independent and default off. Tests cover two consumers, direct and facade entry points, nested requests, and depth, operation and generated byte limits. [Permission tests](../../tests/pipeline-consumer/tests/input_permissions.rs) · [URL control](examples/m6-url-denied.md) |
| General macro and TIM program compatibility | Unsupported | Arbitrary macro programs, side-effecting built-ins and general TIM evaluation exceed the bounded dialect target. [Located coverage diagnostic](examples/m6-bounded-tim.md) |
| Built-in light presentation theme | Supported | The default component and sequence presenters use shared light canvas, hierarchy tints, legible text, and accented ports and activations. Sequence message labels show the diagram underneath unless an arrow background is authored. Structural relation labels are transparent by default and honor arrow-scoped background colors. SVG and PNG use the same scene. [Nested component diagram](examples/m6-theme-component.md) · [Sequence alternative](examples/m6-theme-sequence.md) · [One-property override](examples/m6-theme-override.md) |

### Default theme visual review

The published component scene shows separate Billing and Payments package
boundaries with larger group headings. The sequence scene distinguishes
participant headers, the alternative fragment, its branch separator and the
activation. The review used the exported PNGs and separately rasterized each
SVG at its declared logical size. It checked the spacing around label text,
the heading backing where a lifeline passes behind it and the continued
contrast after changing only the sample component fill.
[Component exports](examples/m6-theme-component.md) · [Sequence exports](examples/m6-theme-sequence.md) · [Fill override exports](examples/m6-theme-override.md)

### Bounded TIM inventory

M5 and M6 fixtures exercise literals, variables, assignments, string concatenation,
integer arithmetic, scalar comparisons, boolean expressions, positional procedure
and return-function calls, `!if` / `!elseif` / `!else`, and `!while`. The built-ins in
scope are `%true`, `%false`, `%not`, `%variable_exists`, `%strlen`, `%strpos`,
`%substr`, `%intval`, `%chr`, `%get_variable_value`, `%set_variable_value`
and `%splitstr`. The library follow-up verifies single-line legacy defines,
named calls, inline returns and `!foreach` over flat scalar arrays. General
JSON evaluation and effectful built-ins such as file and environment reads
remain unsupported. Expansion shares the M4a depth, operation and generated
byte budgets across a request. Failed expansion retains the commands that had
already been recognized and marks the result partial. [Executable comparisons and limits](plantuml-library-preprocessing.md) · [Grant and budget tests](../../tests/pipeline-consumer/tests/input_permissions.rs) · [Preprocessor guide](https://plantuml.com/preprocessing)

## Component scope

The [component declaration inventory](plantuml-component-shapes.md) records
the tested PlantUML shapes, context-dependent family dispatch, SVG and PNG
evidence, and remaining gaps by shape. The [Component presentation follow-up](plantuml-component-style-gaps.md) covers `componentStyle`, compact Node colors and quoted labels with parenthesized use-case aliases.

[Nested packages and component relations](examples/nested-packages.md) ·
[Port ownership and cross-package relations](examples/component-ports.md) ·
[Hidden and directed edge](examples/hidden-edge.md) ·
[Component note and its target](examples/component-note.md)

Queries cover component identities and aliases, package containment, ports, cross-package relations and hidden-edge direction. In component diagrams, an undeclared bare endpoint resolves to an implicit interface. A bracketed endpoint resolves to an implicit component. [Implicit interface example](examples/component-layout.md) A local include or procedure can be traced to its authored source. Strict and recovering analysis distinguish malformed declarations, recognized but unsupported commands and unrecognized input. [Consumer tests and reproduction](../../tests/pipeline-consumer/README.md#plantuml-component-analysis-m2) · [Component fixtures](../../tests/pipeline-consumer/fixtures/m2)

Component notes resolve their attachments without creating inventory entries. [Note example](examples/component-note.md)


## Browser package

`provide-browser-wasm` packages the same PlantUML analysis facade for browser
consumers. Component and sequence blocks can be inspected as AST or model and
rendered by block ID as SVG or PNG. The packed consumer verifies mixed and
recoverable inputs, shared v1 schema and native parity, UTF-8 ranges, and
component and sequence output in Chromium. Local includes use caller-supplied
virtual files and default-off grants. Bundled C4 uses the same facade policy.
Async inspection and rendering accept per-call URL includes and themes. [Browser package](../../crates/bindings/wasm/README.md) ·
[Packed consumer checks](../../tests/browser-consumer/README.md)

## C4 container scope

The unchanged example exercises `Person(alias, title)`,
`Container(alias, title, technology)` and `Rel(source, target, label)`.
It grants bundled libraries, macros, functions and expressions, conditionals,
and loops independently. Structural queries preserve the two aliases,
titles and stereotypes, the directed relation and its label, and the spans
of all three authored calls. [Gallery example](examples/c4-container.md) ·
[M5 analysis and negative control](plantuml-m5.md)

| Visible fact | Java PlantUML 1.2026.2 oracle and diagrs export |
|---|---|
| Person | Dark blue `#08427B` with border `#073B6F`, white italic «person», white pictogram and bold User |
| Container | Blue `#438DD5` with border `#3C7FC0`, white italic «container», bold API and italic [Rust] |
| External container | Gray `#B3B3B3` with border `#A6A6A6`, white italic «external_container», bold Customer gateway, italic [HTTPS] and the description Outside the system |
| Relationship | Gray `#666666` arrow from User to API and bold calls |

The pinned JAR's `-preproc` output identifies the rectangle stereotype
styles, sprite declaration and the expanded heading and technology lines.
The JAR's `-tsvg -pipe` output supplies the color and text observations
above. The [bundled source notes](../../crates/notations/plantuml/stdlib/c4/README.md)
record the original declarations and mask. The gallery generator checks SVG
labels and paint colors. The public consumer tests verify card and sprite
bounds, directed endpoints, decoded PNG pixels and identical SVG from
equivalent handwritten declarations. The local procedure named `Person`
renders its own rectangle. [Consumer tests](../../tests/pipeline-consumer/tests/c4_presentation.rs)

Diagrs and the pinned Java references place the two cards vertically. Diagrs
uses Golos Text and an open arrowhead; the default Java reference uses a filled arrowhead.
Font metrics, padding, stroke widths and sprite rasterization can differ.

`support-plantuml-c4-external-containers` adds the original `Container_Ext`
procedure from C4-PlantUML 2.13.0. The synthetic case checks the external and
internal rectangle roles, the directed `Submits entries` relation and authored
invocation spans. SVG checks cover fill, border and labels, and decoded PNG
checks cover both card fills. A variant with `$link` preserves the gateway's
URL in SVG. Omitting any of the five grants produces a located policy
diagnostic and the following independent block still renders.
[Synthetic input](../../tests/plantuml-baseline/cases/c4-external-containers/input.puml) ·
[Pinned Java SVG](../../tests/plantuml-baseline/cases/c4-external-containers/java.svg) ·
[Consumer tests](../../tests/pipeline-consumer/tests/c4_presentation.rs)

Direct calls to bundled unquoted procedures accept multiword labels composed
of identifiers alongside named literal arguments, including inside an active
conditional. Paired SVGs check the element labels,
descriptions, technology and comma-bearing relationship label.
[Library preprocessing evidence](plantuml-library-preprocessing.md)

The bundled `Person` example with `$tags="verified+internal"` retains the roles
`verified`, `internal` and `person` in order. Native and WASM preserve the authored
invocation and render the ordered stereotypes. The paired Java and diagrs
SVGs also show the default person and container colors. Custom tag styles,
legends and property tables remain open.
[Synthetic input](../../tests/pipeline-consumer/fixtures/library-preprocessing/c4-tag-order.puml) ·
[Java oracle and property-table gap](../../openspec/changes/complete-plantuml-themes-and-stdlib/evidence/c4-legacy-draft.md)

The five grants are `bundled_libraries`, `macros_and_procedures`,
`functions_and_expressions`, `conditionals` and `loops`. The two-grant
portal profile enables only the first two. Alternate shapes, custom sprite
arguments, other C4 macros and exact geometry remain outside the verified scope.

[Default-off bundled include](examples/c4-include-denied.md) ·
[Independent macro grant](examples/c4-macros-denied.md)
