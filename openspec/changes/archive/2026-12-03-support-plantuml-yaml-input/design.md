## Implementation and evidence

Use a maintained Rust YAML parser and its position information where available. Translate basic mappings, sequences and scalars into the existing data model within the existing resource limits. Probe oracle behavior and record any deliberate initial exclusions such as alias graphs, tags and multi-document YAML. Follow the completed comment scanner and preserve raw data input without UML comment rewriting.

Pinned PlantUML uses a dedicated data renderer for these diagrams. Build a shared measured presentation for JSON and YAML over the existing typed values and use dedicated data placement for table bounds and row-to-child connectors. Verify decoded display text separately from authored lexemes. Keep numeric tokens exact and distinguish strings, booleans, null and empty collections in inspection. Compare scalar display, ordering, nesting and readable geometry with the oracle on the existing JSON fixture and new synthetic YAML fixtures. Cover both SVG and PNG.

## PlantUML YAML compatibility follow-up

PlantUML 1.2026.2 displays a standalone bare `%` as a scalar string and bracket-prefixed block text such as `[west] region` or `- [v3] queued` as a complete mapping key or sequence value. Keep Saphyr for standard YAML. Handle the confirmed extensions in the PlantUML compatibility adapter and use same-width parser substitutions confirmed by Saphyr scalar events. Resolve character markers against authored UTF-8 bytes. Recognize plain bracket labels and reserve leading flow separators and closing delimiters in the suffix so a multiline flow collection can retain its original brackets. Keep standard flow collections, quoted values, comments, block scalars and unsupported YAML constructs on their existing paths.

The oracle accepts `@enduml` as a YAML closing marker and ignores a following redundant `@endyaml`, allowing intervening blank lines and PlantUML line comments. Use the document framing path and its existing literal-body detection. Keep both supported closing forms and allow a following UML sibling to render normally. Preserve closing-marker text inside the YAML body when it is part of a quoted or block scalar.

The private corpus contains four YAML failures. One has a bare percent value before the legacy close, two encounter the legacy close first, and one uses bracket-prefixed block keys and list items. Recheck all four after the fixes using the source unchanged. Publish equivalent original fixtures and report private replay results as aggregate counts.
