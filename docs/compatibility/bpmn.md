# BPMN XML support

BPMN 2.0 XML is a planned input notation for diagrs. Kroki accepts the XML document
as the source of a `POST /bpmn/svg` request. Its companion passes the document to
the bpmn-js viewer's `importXML` and exports the imported view with `saveSVG`.
The gallery example is a Camunda Modeler export named `bpmn.xml`. A `.bpmn`
file can carry the same XML vocabulary. [Kroki example](https://kroki.io/examples.html#bpmn) ·
[Pinned conversion code](https://github.com/yuzutech/kroki/blob/6ff217b8be329f50d6952c8c49da6285f8c511a0/bpmn/src/worker.js) ·
[OMG BPMN 2.0.2 and XML schemas](https://www.omg.org/spec/BPMN/2.0.2/)

Implementation is tracked by [BPMN XML analysis](../../openspec/changes/analyze-bpmn-xml/proposal.md) and [authored-plane rendering](../../openspec/changes/render-bpmn-di/proposal.md).

| Input or behavior | Status | First acceptance case |
|---|---|---|
| Process elements and sequence flows | Planned | Inspect a start event, task, exclusive gateway, two branches and end events. Resolve each flow's authored `sourceRef` and `targetRef` to stable IDs and report UTF-8 source ranges. |
| BPMN Diagram Interchange (BPMN DI) | Planned | Resolve a diagram plane, shapes and edges to their semantic elements through `bpmnElement`. Preserve authored bounds, edge waypoints and label bounds where present. Render the selected plane through the shared scene. |
| Analysis with no DI | Planned | Removing the DI from the fixture preserves queryable process facts. Report the availability of the authored view separately. |
| Namespace-aware parsing and recovery | Planned | Equivalent XML namespace prefixes yield the same facts. A dangling flow reference has a located diagnostic. Preserve the supported portion of the model. |

An initial conformance pair should use an unchanged modeler export and the same
process without its diagram plane. Use Kroki or pinned bpmn-js locally for the
authored-view comparison. The first slice covers process documentation and
inspection. Execution semantics, vendor extensions and automatic layout of
processes without DI require separately scoped work.
