## Case documents

Use JSON with a checked-in schema. Give each case a stable identity within its notation, an English description, fixture references, explicit execution options when needed, reviewed assertions and a selection of output to publish. Existing reviewed expectations may be referenced by file and field. Keep one authoritative copy of input bytes and each expected fact.

## Execution and publication

Run the unchanged fixture through the public consumer API, including any declared permissions and fixture resources. Compare the observed output with the declared expectations before generating the page. Place each renderable block's SVG inline immediately after the input, in document order. Generate the images with the diagrs renderer using the analyzed blocks from that case. Show verified semantic observations below the visual result. Label a partial preview and show its diagnostic. For a block with no diagram, show its diagnostic or the reason rendering is unavailable in its place.

Commit generated pages so that links work in a plain Git checkout. Provide a deterministic check command that fails on stale or missing output. Link examples to the relevant rows, including shared features. Future notations use the same case structure with their own fixtures and runner. A planned row without a runnable case keeps its existing status.
