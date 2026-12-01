# PlantUML input support

**Component diagrams have partial syntax and analysis support.** The remaining diagram types have no dedicated frontend in the M2 revision (`9ea4753`). The rows follow the two diagram lists on the [PlantUML home page](https://plantuml.com/). The comparison target is [PlantUML 1.2026.2](../../tests/plantuml-baseline/README.md).

Syntax describes the source that diagrs parses into its public AST. Analysis describes the facts a caller can query from the resulting family model. A partial status applies to the diagram type as a whole. [Status definitions](README.md#reading-the-stages)

## UML diagrams

| Diagram type | Syntax | Analysis |
|---|---|---|
| Sequence | Unsupported | Unsupported |
| Use case | Unsupported | Unsupported |
| Class | Unsupported | Unsupported |
| Object | Unsupported | Unsupported |
| Activity (including legacy syntax) | Unsupported | Unsupported |
| [Component](#component-scope) | Partial | Partial |
| Deployment | Unsupported | Unsupported |
| State | Unsupported | Unsupported |
| Timing | Unsupported | Unsupported |

## Non-UML diagrams

| Diagram type | Syntax | Analysis |
|---|---|---|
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

## Shared PlantUML language features

These statuses describe processing the feature in an M2 component document. Each diagram family still needs its own frontend. The linked [consumer tests](../../tests/pipeline-consumer/tests/plantuml.rs) exercise successful expansion, source locations and recovery.

| Feature | Input support | Verified scope or gap |
|---|---|---|
| Diagram delimiters and multiple blocks | Supported | Separate `@startuml` blocks have independent inventories and diagnostics. [Consumer tests](../../tests/pipeline-consumer/tests/plantuml.rs) |
| Comments | Partial | Command and source ranges survive the tested block comments. Other comment placements have no coverage claim. [Comment tests](../../tests/pipeline-consumer/tests/plantuml.rs) |
| Local file includes | Partial | Relative `!include` uses the caller's resolver and preserves nested include sites. Includes inside a procedure are unsupported. [Nested include fixture](../../tests/pipeline-consumer/fixtures/m2/expansion.puml) · [Include handling](../../crates/notations/plantuml/src/preprocess.rs) |
| Standard-library and URL includes | Unsupported | The resolver accepts local relative paths. The standard C4 container include is a planned case. [Include handling](../../crates/notations/plantuml/src/preprocess.rs) · [C4 scope](../../openspec/changes/expand-plantuml-conformance/specs/notations/plantuml/c4-container-input/spec.md) |
| Macros and procedures | Partial | Local `!procedure` calls with positional literal arguments expand and preserve invocation and definition spans. Legacy `!define` and `!definelong` lack expansion. [Procedure fixture](../../tests/pipeline-consumer/fixtures/m2/expansion.puml) · [Preprocessor](../../crates/notations/plantuml/src/preprocess.rs) |
| TIM expressions and control flow | Unsupported | Arithmetic arguments and built-ins such as `%version()` produce diagnostics. Conditional, loop and function directives lack evaluation. [Expression fixture](../../tests/pipeline-consumer/fixtures/m2/expressions.puml) · [Preprocessor](../../crates/notations/plantuml/src/preprocess.rs) |
| Style blocks | Partial | The AST and analysis expose the tested `<style>` selector and property with their source. Resolving competing declarations is planned. [Style fixture](../../tests/plantuml-baseline/cases/hidden-edge/input.puml) · [Consumer assertions](../../tests/pipeline-consumer/tests/plantuml.rs) |
| Skin parameters and themes | Unsupported | `skinparam` and `!theme` have no implemented style semantics. [Command parser](../../crates/notations/plantuml/src/ast.rs) · [Preprocessor](../../crates/notations/plantuml/src/preprocess.rs) |

## Component scope

Queries cover component identities and aliases, package containment, ports, cross-package relations and hidden-edge direction. A local include or procedure can be traced to its authored source. Strict and recovering analysis distinguish malformed declarations, recognized but unsupported commands and unrecognized input. [Consumer tests and reproduction](../../tests/pipeline-consumer/README.md#plantuml-component-analysis-m2) · [Component fixtures](../../tests/pipeline-consumer/fixtures/m2)

A component note can leave a partial model. Strict validation reports the unsupported command and recovery retains the surrounding declarations. [Note fixture](../../tests/pipeline-consumer/fixtures/m2/unsupported.puml)
