# PlantUML Component presentation modes and inline Node colors

Verified by `close-plantuml-component-style-gaps` against Java PlantUML
1.2026.2 (`bb8550d`) with conventional structural output.
[Digest-pinned oracle](../../tests/plantuml-baseline/README.md)

| Original fixture | Verified behavior |
|---|---|
| [Component shapes](../../tests/pipeline-consumer/fixtures/compatibility/component-style-gaps/component.puml) | `uml2` uses an inset badge. `uml1` uses two tabs across the left edge of a leaf. `rectangle` draws a plain body. The values are case-insensitive, and an omitted or unknown value uses UML2. Explicit components, bracketed declarations and implicit bracketed endpoints take the setting active when they are created. Rectangle and interface controls keep their own shapes. |
| [Nested components and files](../../tests/pipeline-consumer/fixtures/compatibility/component-style-gaps/folder.puml) | Compound components keep the upper-right badge in UML1 and UML2. Rectangle mode removes it. Nested Folder and File declarations and a targeted note work alongside the compound component. |
| [Compact Node colors](../../tests/pipeline-consumer/fixtures/compatibility/component-style-gaps/node.puml) | `#Application{` sets the Node fill to `#C2F0FF` and keeps the configured blue border. `#back:Pink;line:Green{` overrides both channels. A space before `{` gives the same fill. Removing the inline fill restores the configured gold. Node identity, child containment and color origins survive analysis. |
| [Parenthesized use-case alias](../../tests/pipeline-consumer/fixtures/compatibility/component-style-gaps/use-case.puml) | A quoted display name immediately followed by `as (Alias)` creates an explicit use-case symbol in the DESCRIPTION subset. Bare references resolve to the original alias. The filled ellipse and labeled dependency also appear with the `(Display name) as Alias` control. Java treats whitespace inside the parentheses as part of the alias. Diagrs reports that spelling as incomplete. |

The render comparison checks badge and tab placement relative to the body,
the control shapes, visible labels, SVG fill and stroke, and PNG color.
The [ELK routing holdout](../../tests/pipeline-consumer/fixtures/compatibility/component-style-gaps/tab-routes.puml)
checks that the arrows attach to the outer edges of the visible UML1 tabs.
The Rust tests also check the UML1 right label margin with ELK and Rust
Graphviz. Measurements and styling use the existing structural presenter. Exact Java
geometry and the shorthand inventory of the dedicated Use Case model remain
outside the verified scope. The compact color form was verified on Nodes in
Component blocks. The CLI continues to select `graphviz-rust` by default.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p diagrs-cli
python3 -B tests/plantuml-style-cascade/component_styles.py \
  --jar /path/to/plantuml-1.2026.2.jar --diagrs target/debug/diagrs
CARGO_INCREMENTAL=0 cargo test --locked -p pipeline-consumer \
  --features render,classic-layout --test plantuml_component_symbols
```

[SVG and PNG comparison](../../tests/plantuml-style-cascade/component_styles.py) ·
[Typed model, source ranges and precedence tests](../../tests/pipeline-consumer/tests/plantuml_component_symbols.rs)
