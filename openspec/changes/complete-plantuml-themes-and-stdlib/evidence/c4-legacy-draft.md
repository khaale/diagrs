# C4 legacy draft evidence

The [original synthetic input](c4-property-table.puml) is byte-for-byte from
the draft. The [tag-order fixture](../../../../tests/pipeline-consumer/fixtures/library-preprocessing/c4-tag-order.puml)
removes the three property calls and preserves the element and relation calls.

## Pinned Java acceptance

PlantUML 1.2026.2 expands the original `Person` call to a rectangle with
`<<verified>><<internal>><<person>>`. Its label ends with these Creole rows.

```text
| Region |= North | |
| Owner |= Platform | Primary |
```

In the Java SVG, both rows are inside the `U` entity and the three stereotypes
appear in authored order. `Api` and `Next` have no property cells. The relation
goes from `U` to `Api` with `calls, reads` and `[HTTPS]`. In the tag-order variant,
both renderers show that stereotype order, the card labels and descriptions,
and the default dark blue person and blue container fills. In the rendered
images Java stacks the stereotypes vertically and diagrs places them on one line.

Run the [pinned oracle](../../../../tests/plantuml-baseline/library-preprocessing.py)
with `--jar PATH --diagrs PATH` to check the paired tag-order SVG and the
Java property-table SVG. Its optional `--out DIR` writes the images.

## Remaining property-table work

At `67a68dd`, the property commands at bytes `37..60`, `61..91` and
`92..135` are unrecognized, and the tagged `Person` call at `136..204` fails
during TIM evaluation. Restoring the pinned mask helpers recovers the
tagged element. The three property calls still produce located diagnostics.

An isolated overlay with the draft's additional pinned property definitions
also leaves those three calls and the library's
`SetPropertyHeader("Property","Value")` initializer unrecognized. A diagnostic
probe prefixing those three function names with `$` completes and renders the
five property cells. The upstream spellings need general dispatch for standalone
TIM function calls with bare identifiers, including at library load time. To
close the gap, verify permission and budget handling for that dispatch, then
compare the first row's padding, the visible table and the one-element lifetime
of the rows against the pinned SVG.

## Draft disposition

| Draft material | Disposition |
| --- | --- |
| Tracked `preprocess.rs`, `tim_expression.rs`, `tim_runtime.rs` and `input_permissions.rs` | Kept the current bounded runtime and grant coverage from `cac0284`. |
| Tracked `C4.puml` and snapshot README | Restored four mask helpers from the pinned JAR at their upstream line numbers. Property helpers and the default header initializer stay deferred. Updated the retained-line inventory. |
| Tracked compatibility index and PlantUML matrix, and untracked preprocessing inventory | Kept the current inventory and updated the supported C4 scope. |
| Untracked `c4-library.puml` and its Rust and Python assertions | Preserved the input here, retained Java-only property acceptance checks, and adapted the assertions for verified tag order to the current native, browser and oracle suites. |
| Untracked `invalid-call.puml`, `legacy-library.puml`, `legacy.iuml` and `theme-library.puml`, and the other Rust and Python checks | Kept the verified regression coverage from `cac0284`. Multiline `!definelong` remains outside the bounded profile. |
