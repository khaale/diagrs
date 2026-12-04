## Dependency and integration

Use the full-layout adapter evidence from `evaluate-structural-tala` and review the pinned `d2-rs-tala` reference at `3d5c615d23b8b567373c6f9fedc28df4adac03c8`. Resolve license notices, dependency distribution and the Rust toolchain requirement before integrating. The optional feature must build in a reproducible checkout, without depending on the ignored `references/` directory. Keep TALA opt-in at build and selection time. Qualify the Rust application and native CLI before considering browser packaging.

Implement the engine against the shared structural layout interface. Pass measured dimensions, fixed-size content, container insets, identifiers, containment, link labels and authored constraints through the adapter. Use the evaluated D2-informed input where it applies to the shared contract. Keep candidate selection deterministic with a bounded seed set. Convert the selected boxes and routes to the root view coordinate frame and render with the shared presenter and exporters. Preserve routing direction, markers, and notes using shared geometry and presentation contracts. Diagnose unsupported exact member and port anchors, unsatisfied fixed geometry and other required constraints with the existing layout error path.

## Authored syntax

```plantuml
@startuml
!pragma layout elk
' @diagrs engine tala

package "Presentation Layer" as presentation {
  component Controller
}
package "Data Transfer Objects" {
  ' @diagrs tala near presentation
  ' @diagrs tala direction right
  component OrderDTO
}
Controller --> OrderDTO
@enduml
```

The header selector can appear before or after the PlantUML pragma in the initial header region. Treat its value as a diagrs engine name and pass it through normal availability checks. The precedence is explicit per-call or CLI selection, the diagrs comment selector, the PlantUML pragma, the application default, then the library default. Keep both authored requests and preserve the effective request's origin for diagnostics. A plain CLI invocation can render both TALA and ELK blocks in the same batch.

Read directives through the PlantUML comment and block boundaries. Recognize standalone authored line comments in the diagram header and the initial comments of each package body. Attach package directives to the resolved occurrence so nested packages work and the source package needs no alias. Resolve the target of `near` with the frontend's scoped symbol resolution and report ambiguous resolution. Place `position left=<integer> top=<integer>` in the same package scope. The pair gives a required root-view top-left position in logical pixels at layout time. Canvas fitting and export scaling are separate. Treat proximity as a preference and direction as a local flow constraint. Report duplicate or malformed directives and unknown targets with their authored spans. TALA-specific hint validation affects only TALA layout. Ordinary comments, literal note and code contents, and text introduced by preprocessing remain inert as directives.
