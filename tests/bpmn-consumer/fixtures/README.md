# BPMN analysis fixtures

[branching.bpmn](branching.bpmn) is an original diagrs example. Its bytes are
the unchanged output of `saveXML({ format: true })` from
[bpmn-js Modeler 18.6.1](https://www.npmjs.com/package/bpmn-js/v/18.6.1).
The modeler imported an original test drawing specified with the process,
occurrence IDs and coordinates below and reported zero import warnings. No
third-party diagram was copied. The fixture is distributed with the project.

SHA-256 of the modeler export:
`3e2966495c922d290967d52aecd0ccb128aef9c5661464948bfb429e4f3ac218`.

- [branching-no-di.bpmn](branching-no-di.bpmn) removes the complete
  `BPMNDiagram` element. The process declaration and contents are identical.
- [branching-prefixes.bpmn](branching-prefixes.bpmn) changes the four namespace
  prefixes to `model`, `view`, `coords` and `drawing`.
- [branching-dangling.bpmn](branching-dangling.bpmn) changes the `No` flow's
  target from `Rejected` to `Missing_é`.
- [branching-two-planes.bpmn](branching-two-planes.bpmn) adds a view with
  `_Alternate` appended to diagram, plane and occurrence IDs, a different
  horizontal spacing and a new origin. Routes still meet their shapes.
  Semantic IDs are shared across the two views.

## Expected facts

In the `Intake` process, `Begin` connects `Start` to `Review`, and
`Evaluate` connects `Review` to `Decision`. The two flows from
`Decision` are `Yes` to `Accepted` and `No` to `Rejected`. The flow
declarations precede the node declarations. The task's decoded name is
`Réviser & décider`. The authored value spells the ampersand `&#38;`.

`Intake_Diagram` contains `Intake_Plane`, which references `Intake`.
Occurrence IDs append `_di` to the corresponding node or flow ID.
Rectangles use `(x, y, width, height)` in authored coordinates.

| Element | Kind | Bounds or ordered route | Label bounds |
|---|---|---|---|
| Start | Start event | (100, 152, 36, 36) | (85, 195, 66, 14) |
| Review | Task | (185, 130, 120, 80) | |
| Decision | Exclusive gateway | (355, 145, 50, 50) | (335, 201, 88, 14) |
| Accepted | End event | (505, 82, 36, 36) | (490, 58, 66, 14) |
| Rejected | End event | (505, 222, 36, 36) | (490, 267, 66, 14) |
| Begin | Sequence flow | (136, 170), (185, 170) | |
| Evaluate | Sequence flow | (305, 170), (355, 170) | |
| Yes | Sequence flow | (380, 145), (380, 100), (505, 100) | (424, 82, 30, 14) |
| No | Sequence flow | (380, 195), (380, 240), (505, 240) | (424, 222, 30, 14) |
