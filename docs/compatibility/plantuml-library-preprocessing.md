# PlantUML library preprocessing

[OpenSpec change](../../openspec/changes/archive/2026-12-03-complete-plantuml-library-preprocessing/proposal.md) · [PlantUML support matrix](plantuml.md) · [Java PlantUML 1.2026.2 oracle](../../tests/plantuml-baseline/README.md)

The inventory follows the original C4 Container, Context and shared C4
definitions retained from the pinned JAR, the bounded local-theme path, and
two independently authored forms of legacy `!define`. The Java source checks
use `EaterAffectationDefine`, `EaterLegacyDefine`, `EaterFunctionCall`,
`CodeIteratorForeach` and `SplitStr` from the pinned release. The support
statements below refer to UML preprocessing before family dispatch. The
semantic and rendering examples use structural diagrams.

| Construct | Verified scope and evidence |
|---|---|
| Object-like `!define` | The replacement is captured when the declaration is encountered and substituted at identifier boundaries in commands. With the expression grant, the [theme example](../../tests/pipeline-consumer/fixtures/library-preprocessing/theme-capture.puml) captures the caller's color through a TIM variable and retains the definition origin after the variable changes. The [literal example](../../tests/pipeline-consumer/fixtures/library-preprocessing/literal.puml) expands a component and both the endpoint and label of an edge. |
| Parameterized `!define` | Single-line templates accept required positional text arguments, including quoted text and quoted commas. The [parameterized example](../../tests/pipeline-consumer/fixtures/library-preprocessing/parameterized.puml) expands a component label and alias. The macro grant is required for either form. Generated commands carry the invocation site and definition. Recursive and oversized expansion produce located limit diagnostics. |
| Local library calls | The [procedure library](../../tests/pipeline-consumer/fixtures/library-preprocessing/signals.iuml) uses nested procedures, scalar defaults, and named arguments, including names supplied out of declaration order. The public model retains both call sites and both definitions for generated components. The [macro-only example](../../tests/pipeline-consumer/fixtures/library-preprocessing/named-macro-only.puml) forwards comma-bearing text as both a positional argument and a named argument with the same key as the caller parameter. A named return-function call supplies the relationship label and contributes its definition to the relationship origin. |
| Bundled C4 calls | The [named Container example](../../tests/pipeline-consumer/fixtures/library-preprocessing/c4-named.puml) exercises the pinned unquoted wrapper with named label and technology and omitted defaults. Both images contain the person and container roles, the technology and the labeled relationship. The [unquoted call example](../../tests/pipeline-consumer/fixtures/library-preprocessing/c4-arguments.puml) passes a multiword label made of identifiers alongside named arguments, including descriptions and a relationship label containing commas. The supported resource set is the same embedded C4 subset used by the [existing C4 example](examples/c4-container.md). |
| Return functions and scalar expressions | Block returns and single-line `!function … !return …` execute with the expression grant. The library example uses scalar string concatenation. The C4 snapshot also exercises scalar assignments and defaults, comparisons, arithmetic, and the existing pure string and integer built-ins. |
| Conditions, `!undef` and iteration | `!if`, `!elseif`, `!else`, and `!while` retain their existing independent grants. Single-identifier `!ifdef` and `!ifndef` and object-definition `!undef` are covered by the [guard example](../../tests/pipeline-consumer/fixtures/library-preprocessing/definition-guards.puml). The [local theme and iteration example](../../tests/pipeline-consumer/fixtures/library-preprocessing/control.puml) verifies an active theme branch and ordered `!foreach` expansion. |
| Iteration input and built-ins | `!foreach` accepts flat JSON arrays of strings and signed integers, or arrays produced by `%splitstr`. The split uses a set of delimiter characters and skips empty fields, as does the pinned Java implementation. The retained C4 header-column helper uses these two operations. The [loop scope example](../../tests/pipeline-consumer/fixtures/library-preprocessing/foreach-scope.puml) also verifies reassignment and rebinding inside a return function. The examples verify the operations independently of the C4 property-table output. |

Diagrs validates named procedure and return-function arguments before
evaluating their expressions. The public tests cover unknown and duplicate
names and missing required arguments. Each diagnostic points to the call site
and expansion continues with the state from before the rejected call.

The supported profile uses literal procedure defaults and single-line
macro templates. The verified quoted argument subset covers literal text
without TIM sigils. Additional PlantUML forms include `!definelong`,
legacy default parameters and overloads, boolean formulas in `!ifdef`,
nested JSON, JSON object iteration, `%splitstr_regex`, and dynamic invocation.
These forms remain outside the verified subset. Boolean elements in loop
arrays are outside this profile. Java 1.2026.2 rejects interpolating them into
a diagram command. Operations that read files,
URLs or environment data through TIM built-ins remain unsupported.
Authored include and theme directives use their existing resource grants.
A function return that spells a preprocessor directive gets a coverage
diagnostic at the call site. Interpolation also preserves the keyword of
an authored directive.
Embedded library coverage applies to the resources listed in the [support
matrix](plantuml.md#c4-container-scope).

Grants are independent and default off. The public controls disable the
macro, local file, expression, conditional or loop grant as applicable, and
check that the denied expansions or resolver requests do not occur. Depth,
operation count and generated bytes share the existing request budgets.
The controls retain the original ranges for denials and limits.

## Reproduce the comparisons

Build the native entry point and run the paired SVG checks against the
[checksum-pinned JAR](../../tests/plantuml-baseline/README.md). Place the output
directory outside the repository if you want to inspect the paired images.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p diagrs-cli --bin diagrs
python3 tests/plantuml-baseline/library-preprocessing.py \
  --jar /path/to/plantuml.jar --diagrs target/debug/diagrs
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer \
  --test input_permissions --test conformance_m5
```

The SVG checks compare labels, the selected branch, and the fill of each
component in the theme example. The Rust suite checks resolved endpoints,
expansion order, provenance and denied effects through the public API.
Geometry follows each renderer's own layout.
