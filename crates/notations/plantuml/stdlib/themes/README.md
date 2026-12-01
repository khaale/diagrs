# Bundled themes

`puml-theme-toy.puml` is the Toy theme from [future-architect/puml-themes](https://github.com/future-architect/puml-themes).
The bytes come from `themes/puml-theme-toy.puml` in the pinned PlantUML 1.2026.2 oracle JAR.
The resource declares Apache License 2.0. [License](LICENSE)

## Cerulean

`puml-theme-cerulean.puml` contains the default style commands from Brett Schwarz’s [Cerulean theme](https://github.com/bschwarz/puml-themes). The pinned PlantUML 1.2026.2 oracle JAR contains the upstream theme at `themes/puml-theme-cerulean.puml` with SHA-256 `335c24148e79b107ef9bdd74c72c671e42f14beba841c8e5e0bebdbbe6109602`. [MIT license](CERULEAN-LICENSE)

To reproduce the snapshot, run `java -jar plantuml-1.2026.2.jar -preproc expand.puml` on these lines.

```plantuml
@startuml
!theme cerulean
component CeruleanThemeProbe
@enduml
```

Remove the start and end markers, the probe component, and the unused `LineColor $LIGHT_DARK` in the nwdiag group style from `expand.preproc`. Expand tabs to four-column stops. Trim trailing whitespace and outer blank lines. The variable is undefined in the upstream theme. The resulting SHA-256 is `ef45327e5f414b80e3d7c77aa52eaf9cff47f0450a1afc5cabb7b04a22ca498d`. This snapshot supplies the upstream default style without running TIM code. The bundled-library grant stays independent of all TIM grants. The snapshot does not export the upstream TIM procedures or accept its variable customizations.
