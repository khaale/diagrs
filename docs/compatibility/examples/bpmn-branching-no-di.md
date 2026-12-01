# BPMN · Intake process without DI

[BPMN support matrix](../bpmn.md) · [Example index](README.md)

The process remains available for inspection. Both renderers report that the document has no diagram plane.

## Input

Uses default input permissions (all grants off).

[`branching-no-di.bpmn`](../../../tests/bpmn-consumer/fixtures/branching-no-di.bpmn)

```text
<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" id="Definitions_Intake" targetNamespace="https://diagrs.example/bpmn" exporter="bpmn-js Modeler" exporterVersion="18.6.1">
  <bpmn:process id="Intake" name="Review request" isExecutable="false">
    <bpmn:sequenceFlow id="Begin" sourceRef="Start" targetRef="Review" />
    <bpmn:sequenceFlow id="Evaluate" sourceRef="Review" targetRef="Decision" />
    <bpmn:sequenceFlow id="Yes" name="Oui" sourceRef="Decision" targetRef="Accepted" />
    <bpmn:sequenceFlow id="No" name="Non" sourceRef="Decision" targetRef="Rejected" />
    <bpmn:startEvent id="Start" name="Reçu">
      <bpmn:outgoing>Begin</bpmn:outgoing>
    </bpmn:startEvent>
    <bpmn:task id="Review" name="Réviser &#38; décider">
      <bpmn:incoming>Begin</bpmn:incoming>
      <bpmn:outgoing>Evaluate</bpmn:outgoing>
    </bpmn:task>
    <bpmn:exclusiveGateway id="Decision" name="Approuvé ?">
      <bpmn:incoming>Evaluate</bpmn:incoming>
      <bpmn:outgoing>Yes</bpmn:outgoing>
      <bpmn:outgoing>No</bpmn:outgoing>
    </bpmn:exclusiveGateway>
    <bpmn:endEvent id="Accepted" name="Accepté">
      <bpmn:incoming>Yes</bpmn:incoming>
    </bpmn:endEvent>
    <bpmn:endEvent id="Rejected" name="Refusé">
      <bpmn:incoming>No</bpmn:incoming>
    </bpmn:endEvent>
  </bpmn:process>
</bpmn:definitions>
```

## Rendered comparison

See [bpmn-js reference provenance](bpmn-js-previews.json) for fixture digests, the pinned viewer bundle and browser environment.

### Block 1

**bpmn-js 18.31.1**

No image. bpmn-js reported `no diagram to display`.

**diagrs 0.1.0**

No image. No authored diagram plane. Supply BPMN DI containing a BPMNDiagram and BPMNPlane.

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.process` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Process identity and flow endpoints

```json
{
  "processes": [
    "Intake"
  ],
  "nodes": [
    {
      "id": "Start",
      "kind": "start_event"
    },
    {
      "id": "Review",
      "kind": "task"
    },
    {
      "id": "Decision",
      "kind": "exclusive_gateway"
    },
    {
      "id": "Accepted",
      "kind": "end_event"
    },
    {
      "id": "Rejected",
      "kind": "end_event"
    }
  ],
  "flows": [
    {
      "id": "Begin",
      "source": "Start",
      "target": "Review"
    },
    {
      "id": "Evaluate",
      "source": "Review",
      "target": "Decision"
    },
    {
      "id": "Yes",
      "source": "Decision",
      "target": "Accepted"
    },
    {
      "id": "No",
      "source": "Decision",
      "target": "Rejected"
    }
  ]
}
```

### Authored diagram and plane inventory in document order

```json
[]
```

</details>
