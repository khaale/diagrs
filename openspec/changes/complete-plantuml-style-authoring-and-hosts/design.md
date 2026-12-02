## Pinned reproductions

Run these original examples with PlantUML 1.2026.2 and the native PlantUML pipe. Use SVG for scoped paint and geometry, PNG for visible colors and portable inspection for authored ranges and associations.

### Compact stylesheet and variables

```plantuml
@startuml
<style>
--surface: #bc88d1;
component { BackGroundColor var(--surface); LineColor #a86329 }
</style>
component Cedar
rectangle Relay
@enduml
```

Java renders Cedar with the two authored colors and leaves Relay at its defaults. The compact line and sheet variable exceed the current line-based parser. Compare this example to the multiline literal equivalent. Preserve each declaration's authored range and the variable use site's origin. The tested compound token `component.checked` did not match a declaration carrying only `<<checked>>`. A whitespace-separated alternative on the same selector line produced a Java style parse error. Depth metadata is consumed by Java's WBS and Mindmap renderers.

### Stereotype typography

```plantuml
@startuml
<style>
participant {
  stereotype {
    FontColor #815529
    FontSize 22
    FontStyle bold
  }
}
</style>
participant Cedar <<blueprint>>
@enduml
```

Java applies the scoped settings to the stereotype on both participant glyphs and retains the participant name's ordinary typography. The corresponding Component `component { stereotype { ... } }` case has the same scope distinction. Pinned Class and Object honor the tested `ClassStereotypeFontColor`, `ClassStereotypeFontSize`, `ObjectStereotypeFontColor` and `ObjectStereotypeFontSize` aliases and leave their labels unchanged for the tested modern stereotype rules. Verify measured growth, per-label paint, and preservation of authored stereotype identity and visibility behavior.

### State composite body

```plantuml
@startuml
<style>
stateDiagram {
  stateBody {
    BackGroundColor #bc88d1
  }
}
</style>
state Cedar {
  [*] --> Relay
  Relay --> [*]
}
Cedar --> Harbor
@enduml
```

Java paints the rounded lower region with the authored fill while retaining the heading, contour, interior nodes and outgoing transition. The existing State presenter uses one surface. Verify the visible color below the heading, the boundary at both bottom corners and stable endpoint associations. Use the existing shared scene primitives.
