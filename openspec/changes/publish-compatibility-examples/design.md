## Case documents

Use JSON with a checked-in schema. Give each case a stable identity within its notation, an English description, fixture references, explicit execution options when needed, reviewed assertions and a selection of output to publish. Existing reviewed expectations may be referenced by file and field. Keep one authoritative copy of input bytes and each expected fact.

## Execution and publication

Run the unchanged fixture through the public consumer API, including any declared permissions and fixture resources. Compare the observed output with the declared expectations before generating the page. A partial or invalid case can pass its assertions on completeness, diagnostics and the surviving model. Present those limits explicitly. When a case demonstrates rendering, include a real artifact exported by diagrs.

Commit generated pages so that links work in a plain Git checkout. Provide a deterministic check command that fails on stale or missing output. Link examples to the relevant rows, including shared features. Future notations use the same case structure with their own fixtures and runner. A planned row without a runnable case keeps its existing status.
