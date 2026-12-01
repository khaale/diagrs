# BPMN · Intake branching

[BPMN support matrix](../bpmn.md) · [Example index](README.md)

The default authored plane shows an intake task and exclusive gateway with named Yes and No branches.

## Input

Uses default input permissions (all grants off).

[`branching.bpmn`](../../../tests/bpmn-consumer/fixtures/branching.bpmn)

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
  <bpmndi:BPMNDiagram id="Intake_Diagram" name="Intake overview">
    <bpmndi:BPMNPlane id="Intake_Plane" bpmnElement="Intake">
      <bpmndi:BPMNShape id="Start_di" bpmnElement="Start">
        <dc:Bounds x="100" y="152" width="36" height="36" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="85" y="195" width="66" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Review_di" bpmnElement="Review">
        <dc:Bounds x="185" y="130" width="120" height="80" />
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Decision_di" bpmnElement="Decision" isMarkerVisible="true">
        <dc:Bounds x="355" y="145" width="50" height="50" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="335" y="201" width="88" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Accepted_di" bpmnElement="Accepted">
        <dc:Bounds x="505" y="82" width="36" height="36" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="490" y="58" width="66" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Rejected_di" bpmnElement="Rejected">
        <dc:Bounds x="505" y="222" width="36" height="36" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="490" y="267" width="66" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="Begin_di" bpmnElement="Begin">
        <di:waypoint x="136" y="170" />
        <di:waypoint x="185" y="170" />
      </bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="Evaluate_di" bpmnElement="Evaluate">
        <di:waypoint x="305" y="170" />
        <di:waypoint x="355" y="170" />
      </bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="Yes_di" bpmnElement="Yes">
        <di:waypoint x="380" y="145" />
        <di:waypoint x="380" y="100" />
        <di:waypoint x="505" y="100" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="424" y="82" width="30" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="No_di" bpmnElement="No">
        <di:waypoint x="380" y="195" />
        <di:waypoint x="380" y="240" />
        <di:waypoint x="505" y="240" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="424" y="222" width="30" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
```

## Rendered comparison

See [bpmn-js reference provenance](bpmn-js-previews.json) for fixture digests, the pinned viewer bundle and browser environment.

### Block 1

**bpmn-js 18.31.1**

[![bpmn-js, BPMN · Intake branching, block 1](bpmn-branching-block-1-bpmn-js.svg)](bpmn-branching-block-1-bpmn-js.svg)

**diagrs 0.1.0**

Preview of diagram `Intake_Diagram`, plane `Intake_Plane`.

[![diagrs, BPMN · Intake branching, block 1](bpmn-branching-block-1.svg)](bpmn-branching-block-1.svg)

[PNG export](bpmn-branching-block-1.png)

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
[
  {
    "diagram_id": "Intake_Diagram",
    "plane_id": "Intake_Plane"
  }
]
```

</details>
