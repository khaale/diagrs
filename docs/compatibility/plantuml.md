# PlantUML input support

**Component, sequence and C4 container inputs have partial syntax and analysis support.** The verified scope includes [M3 component input](../../openspec/changes/render-component-diagrams/proposal.md), [M4 sequence input](../../openspec/changes/support-plantuml-sequences/proposal.md), [M4a input permissions](../../openspec/changes/configure-plantuml-input-permissions/proposal.md) and [M5 conformance](plantuml-m5.md). The rows follow the diagram lists on the [PlantUML home page](https://plantuml.com/). The comparison target is [PlantUML 1.2026.2](../../tests/plantuml-baseline/README.md).

Syntax describes the source that diagrs parses into its public AST. Analysis describes the facts a caller can query from the resulting family model. A partial status applies to the diagram type as a whole. [Status definitions](README.md#reading-the-stages)

## UML diagrams

All nine types are targeted for syntax and semantic analysis. A partial cell records the verified subset; the remaining documented input coverage for that type is planned.

| Diagram type | Syntax | Analysis |
|---|---|---|
| [Sequence](#sequence-scope) | Partial | Partial |
| Use case | Planned | Planned |
| Class | Planned | Planned |
| Object | Planned | Planned |
| Activity (including legacy syntax) | Planned | Planned |
| [Component](#component-scope) | Partial | Partial |
| Deployment | Planned | Planned |
| State | Planned | Planned |
| Timing | Planned | Planned |

## Non-UML diagrams

| Diagram type | Syntax | Analysis |
|---|---|---|
| [C4 container](#c4-container-scope) | Partial | Partial |
| JSON | Unsupported | Unsupported |
| YAML | Unsupported | Unsupported |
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
| Files (file tree) | Unsupported | Unsupported |

## Sequence scope

| Input | Syntax and analysis verified in M4 |
|---|---|
| Message-only block | Named endpoints introduce implicit participants. The AST retains the arrow token and its expanded byte range. The model exposes the sender, receiver, label and authored command origin. [Message-only example](examples/sequence-message.md) |
| Declarations and alternatives | Plain participant names and declared aliases resolve to one identity per block. The AST records `alt`, `else` and `end`; branch queries return direct events in source order. The fixture verifies Cyrillic labels, source ranges and identity reuse across both branches. [Alternative branches example](examples/sequence-branches.md) |
| Directed messages and lifetimes | Simple solid and dashed arrows support `->`, `-->`, `->>`, `-->>` and their leftward forms. Bracketed external endpoints retain their side. The participant inventory excludes outside endpoints. Standalone `activate` / `deactivate` and inline `++` / `--` retain the affected participant and activation boundaries. [External endpoints and lifetimes](examples/sequence-external.md) |
| Teoz parallel messages | `!pragma teoz true` and the `&` marker have source ranges in the AST. The model records the preceding message and its same-branch parallel messages in source order. Both upstream cases verify two groups and three activation intervals. [Teoz #656](examples/sequence-teoz-0006.md) · [Modified #656](examples/sequence-teoz-0008.md) |
| Recovery | A Java-rejected command remains a located diagnostic on a partial sequence block. The preceding participant and sibling blocks are queryable. [Partial sequence example](examples/invalid-sequence.md) · [Analysis tests](../../tests/pipeline-consumer/tests/sequence.rs) |

Decorated and bidirectional arrows, inline activation on external arrows, notes,
other fragment operators, repeated declarations that reorder participants,
explicit ordering and dynamic participant creation or destruction are outside
the verified subset. Commands outside the
subset can leave a partial model. Each block exposes its own completeness and
diagnostics through the facade. [Consumer tests and reproduction](../../tests/pipeline-consumer/README.md#plantuml-sequence-analysis-m4)

## Shared PlantUML language features

Shared features are targeted across supported UML inputs. Partial rows retain verified behavior; their remaining scope is planned subject to the evaluation boundary below. Each diagram family still needs its own frontend. The linked [consumer tests](../../tests/pipeline-consumer/tests/plantuml.rs) exercise successful expansion, source locations and recovery.

| Feature | Input support | Scope |
|---|---|---|
| Diagram delimiters and multiple blocks | Supported | Separate `@startuml` blocks have independent inventories and diagnostics. [Consumer tests](../../tests/pipeline-consumer/tests/plantuml.rs) · [Example](examples/multi-block.md) |
| Mixed component and sequence blocks | Supported | Query both typed families with independently resolved aliases, block origins, completeness and diagnostics. [Mixed-family example](examples/mixed-component-sequence.md) · [Analysis tests](../../tests/pipeline-consumer/tests/sequence.rs) |
| Comments | Partial | Command and source ranges survive the tested block comments. Other comment placements have no coverage claim. [Comment tests](../../tests/pipeline-consumer/tests/plantuml.rs) · [Example](examples/block-comments.md) |
| Local file includes | Partial | With `local_files` enabled, relative `!include` uses the caller's resolver and preserves nested include sites. Includes inside a procedure are unsupported. [Local include](examples/local-include.md) · [Nested includes](examples/nested-includes.md) · [Denied include](examples/local-include-denied.md) |
| Standard-library includes and macro expansion | Partial | With the bundled-library grant, a caller-supplied resolver can dispatch the three versioned C4 resources. The procedure and bounded TIM grants enable the supported literal calls. [M5 evidence](plantuml-m5.md#the-c4-change-measured-against-m4a) · [C4 example](examples/c4-container.md) · [Denied library](examples/c4-include-denied.md) · [Denied macros](examples/c4-macros-denied.md) |
| Other standard-library resources | Planned | Resolve bundled, versioned resources with the standard-library permission. |
| URL resources | Planned | M4a distinguishes denied URL requests from permitted requests that lack coverage. Fetching and remote reference resolution are planned. [Include handling](../../crates/notations/plantuml/src/preprocess.rs) |
| Macros and procedures | Partial | Planned expansion is limited to the documented fixture-backed subset. With `macros_and_procedures` enabled, `!procedure` and `!unquoted procedure` support positional literals, literal defaults and nested calls, with invocation and definition spans. Legacy `!define` and `!definelong` lack expansion. [Nested include and call](examples/nested-includes.md) · [Local procedure](examples/local-person.md) |
| Bounded TIM expressions, functions, conditions and loops | Partial | Independent grants cover the scalar expressions, function calls, conditionals and bounded while loops used by the original C4 definitions. General TIM evaluation and theme programs remain outside the verified scope. [M5 tests](../../tests/pipeline-consumer/tests/conformance_m5.rs) · [Preprocessor](../../crates/notations/plantuml/src/preprocess.rs) · [C4 example](examples/c4-container.md) |
| Style blocks and component style precedence | Partial | The AST preserves structured `<style>` selectors and property origins. For the supported `componentDiagram` entity selectors, analysis resolves valid `#RRGGBB` background, line and font colors and positive integer `FontSize`. The last matching declaration wins per property and carries its source span. Other selectors and values, including stereotypes and named colors, have no computed value. [Effective styles and SVG](examples/component-styles.md) · [Input tests](../../tests/pipeline-consumer/tests/plantuml.rs) |
| Pragmas | Partial | Component blocks accept `!pragma layout <name>` and preserve the last engine request with its origin. Sequence blocks retain `!pragma teoz true` and lower supported parallel markers. [Command parser](../../crates/notations/plantuml/src/ast.rs) · [Input tests](../../tests/pipeline-consumer/tests/plantuml.rs) · [Component ELK](examples/component-layout.md) · [Sequence Teoz](examples/sequence-teoz-0008.md) · [Incomplete pragma](examples/invalid-pragma.md) |
| Skin parameters | Planned | The parser recognizes `skinparam` and emits a coverage diagnostic. [Command parser](../../crates/notations/plantuml/src/ast.rs) · [Partial component example](examples/project-puml-architecture.md) |
| Themes | Planned | The preprocessor gates recognized bundled, local and URL theme requests. Theme loading is planned. [Preprocessor](../../crates/notations/plantuml/src/preprocess.rs) |
| Document annotations and notes | Planned | Commands such as `title`, `legend`, `header`, `footer`, `caption` and `note` produce coverage diagnostics. [Partial component example](examples/component-note.md) · [Command parser](../../crates/notations/plantuml/src/ast.rs) |
| Sprite declarations | Planned | The command parser recognizes `sprite` and reports a coverage diagnostic. [Command parser](../../crates/notations/plantuml/src/ast.rs) |
| Visibility, grouping and orientation directives | Planned | Covers `hide`, `show`, `together` and diagram-wide orientation. Hidden or directional modifiers on individual component edges already have their own AST and model fields. [Command parser](../../crates/notations/plantuml/src/ast.rs) · [Hidden and directed edge](examples/hidden-edge.md) |
| Common text markup and hyperlinks | Planned | Preserve authored text, link targets and their source ranges. Reading a link as data performs no resource access. |
| Runtime permissions for input effects | Supported | Seven independent, default-off grants. Verified with direct and facade analysis, nested input, two consumers, a recording resolver, and depth, operation and generated-output limits. Rendering uses the analyzed block. The evaluation and resource coverage is listed above. [Configuration and test commands](../../tests/pipeline-consumer/README.md#plantuml-input-permissions-m4a) · [Permission tests](../../tests/pipeline-consumer/tests/input_permissions.rs) · [Default-off local include](examples/local-include-denied.md) · [Default-off C4](examples/c4-include-denied.md) · [Independent macro grant](examples/c4-macros-denied.md) |
| General macro and TIM program compatibility | Unsupported | Arbitrary macro programs, functions, conditions and loops exceed the bounded evaluation target. |

### What the remaining support requires

The following engineering assessment uses the verified input scope above. A coverage diagnostic can coexist with a usable component inventory in recovery mode. Consumers can inspect block completeness before using the inventory. [Analysis tests](../../tests/pipeline-consumer/tests/plantuml.rs)

| Area | Remaining work and compatibility concern |
|---|---|
| Mixed-family documents and comments | The mixed-family tests recover a sequence diagnostic while retaining complete sibling blocks. Broader comment support is a lexer task: preserve quoted text and byte ranges when removing comments next to commands or across lines. |
| Local includes | Extend the existing resolver and expansion map. An include inside a procedure needs the correct base file and both the include and invocation chains; a missing file must point to the authored site. |
| Standard library and C4 | The embedded original definitions cover a small default-shape subset. The full stock C4 library and other libraries need broader TIM evaluation, additional structural syntax and presentation support. [C4 acceptance case](../../openspec/changes/expand-plantuml-conformance/specs/notations/plantuml/c4-container-input/spec.md) |
| URL includes | The typed resolver contract can describe URL targets. Remote expansion needs a resource identity and a base for nested relative references. The application can supply a pinned snapshot through a resolver; the parser can then process its text and retain its origin like a local include. |
| Procedures and legacy macros | Literal procedure calls already expand. Named arguments, richer value substitution and legacy definitions need broader parsing and expansion rules. [PlantUML preprocessing](https://plantuml.com/preprocessing) |
| TIM expressions and control flow | This is an interpreter within the frontend. Variables, functions, conditions and loops determine which declarations and edges exist. Skipping an unknown condition can produce a plausible but incorrect catalog inventory. [Expression fixture](../../tests/pipeline-consumer/fixtures/m2/expressions.puml) · [PlantUML preprocessing](https://plantuml.com/preprocessing) |
| Style blocks and precedence | Broader computation requires matching additional selectors, including stereotypes, and interpreting additional property values. [PlantUML styles](https://plantuml.com/style-evolution) |
| Skin parameters | A simple color parameter can map to a presentation property. Wider compatibility needs nested forms, stereotype-specific overrides and the behavior of each parameter. PlantUML retains this deprecated syntax for existing documents, so it remains relevant to unchanged inputs. [PlantUML skin parameters](https://plantuml.com/skinparam) |
| Themes | Resolving a theme name supplies another PlantUML source. Its behavior depends on the commands in that source. For example, the bundled Cerulean theme uses a variable, a conditional, a built-in function and skin parameters. Local overrides must also produce the expected effective style. [Theme documentation](https://plantuml.com/theme) · [Cerulean source](https://github.com/plantuml/plantuml/blob/d987390101d97e7fd9d3ee5ce5de8c6af0ffe69d/src/main/resources/themes/puml-theme-cerulean.puml) |
| Document annotations and notes | A plain title is a small AST addition. Multiline legends and notes need text boundaries and source ranges; an attached note also needs a reference to its target. Inventory queries should keep decorations distinct from catalog entities. |
| Sprites | An input frontend can preserve a declaration, its name and label references before a renderer supports the image. Multiline payload boundaries and the relationship between each reference and its definition matter for analysis. |
| Visibility, grouping and orientation | The syntax is localized. Its meaning belongs in the view: hiding a component should leave its semantic identity queryable, and grouping or orientation should contribute the appropriate layout constraint. |

## Component scope

[Nested packages and component relations](examples/nested-packages.md) ·
[Port ownership and cross-package relations](examples/component-ports.md) ·
[Hidden and directed edge](examples/hidden-edge.md) ·
[Partial recovery around a note](examples/component-note.md)

Queries cover component identities and aliases, package containment, ports, cross-package relations and hidden-edge direction. A local include or procedure can be traced to its authored source. Strict and recovering analysis distinguish malformed declarations, recognized but unsupported commands and unrecognized input. [Consumer tests and reproduction](../../tests/pipeline-consumer/README.md#plantuml-component-analysis-m2) · [Component fixtures](../../tests/pipeline-consumer/fixtures/m2)

A component note can leave a partial model. Strict validation reports the unsupported command and recovery retains the surrounding declarations. [Note fixture](../../tests/pipeline-consumer/fixtures/m2/unsupported.puml)


## Browser package

`provide-browser-wasm` packages the same PlantUML analysis facade for browser
consumers. Component and sequence blocks can be inspected as AST or model and
rendered by block ID as SVG or PNG. The packed consumer verifies mixed and
recoverable inputs, shared v1 schema and native parity, UTF-8 ranges, and
component and sequence output in Chromium. Local includes use caller-supplied
virtual files and default-off grants. Bundled C4 uses the same facade policy.
URL includes remain unsupported. [Browser package](../../crates/bindings/wasm/README.md) ·
[Packed consumer checks](../../tests/browser-consumer/README.md)

## C4 container scope

The [C4 container example](examples/c4-container.md)
verifies `Person(alias, title)`, `Container(alias, title, technology)` and
`Rel(source, target, label)` through the embedded structural definitions
with independent bundled-library, macro, function/expression, conditional and loop grants. Structural queries
return the rectangles, their stereotypes and the relation, with navigation
to the authored calls. The original library emits the technology line and the semantic query exposes the rectangle title.
C4 styles, sprites, technology display, alternate shapes, extended arguments
and other macros are outside the verified scope. [Per-block results, baseline
and negative control](plantuml-m5.md)

[Default-off bundled include](examples/c4-include-denied.md) ·
[Independent macro grant](examples/c4-macros-denied.md)
