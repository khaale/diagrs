# BPMN · Intake alternate view

[BPMN support matrix](../bpmn.md) · [Example index](README.md)

Select Intake_Diagram_Alternate to show wider spacing for the same process, authored in a coordinate frame with negative and fractional values.

## Input

Uses default input permissions (all grants off).

[`branching-two-planes.bpmn`](../../../tests/bpmn-consumer/fixtures/branching-two-planes.bpmn)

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
  <bpmndi:BPMNDiagram id="Intake_Diagram_Alternate" name="Alternate layout">
    <bpmndi:BPMNPlane id="Intake_Plane_Alternate" bpmnElement="Intake">
      <bpmndi:BPMNShape id="Start_di_Alternate" bpmnElement="Start">
        <dc:Bounds x="-225" y="52" width="36" height="36" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="-247.5" y="95" width="66" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Review_di_Alternate" bpmnElement="Review">
        <dc:Bounds x="-97.5" y="30" width="120" height="80" />
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Decision_di_Alternate" bpmnElement="Decision" isMarkerVisible="true">
        <dc:Bounds x="157.5" y="45" width="50" height="50" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="127.5" y="101" width="88" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Accepted_di_Alternate" bpmnElement="Accepted">
        <dc:Bounds x="382.5" y="-18" width="36" height="36" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="360" y="-42" width="66" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="Rejected_di_Alternate" bpmnElement="Rejected">
        <dc:Bounds x="382.5" y="122" width="36" height="36" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="360" y="167" width="66" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="Begin_di_Alternate" bpmnElement="Begin">
        <di:waypoint x="-189" y="70" />
        <di:waypoint x="-97.5" y="70" />
      </bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="Evaluate_di_Alternate" bpmnElement="Evaluate">
        <di:waypoint x="22.5" y="70" />
        <di:waypoint x="157.5" y="70" />
      </bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="Yes_di_Alternate" bpmnElement="Yes">
        <di:waypoint x="182.5" y="45" />
        <di:waypoint x="182.5" y="0" />
        <di:waypoint x="382.5" y="0" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="261" y="-18" width="30" height="14" />
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="No_di_Alternate" bpmnElement="No">
        <di:waypoint x="182.5" y="95" />
        <di:waypoint x="182.5" y="140" />
        <di:waypoint x="382.5" y="140" />
        <bpmndi:BPMNLabel>
          <dc:Bounds x="261" y="122" width="30" height="14" />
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

[![bpmn-js, BPMN · Intake alternate view, block 1](bpmn-branching-two-planes-block-1-bpmn-js.svg)](bpmn-branching-two-planes-block-1-bpmn-js.svg)

**diagrs 0.1.0**

Preview of diagram `Intake_Diagram_Alternate`, plane `Intake_Plane_Alternate`.

[![diagrs, BPMN · Intake alternate view, block 1](bpmn-branching-two-planes-block-1.svg)](bpmn-branching-two-planes-block-1.svg)

[PNG export](bpmn-branching-two-planes-block-1.png)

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
  },
  {
    "diagram_id": "Intake_Diagram_Alternate",
    "plane_id": "Intake_Plane_Alternate"
  }
]
```

</details>
