## Why

PlantUML uses authored highlight directives to distinguish important rows in YAML and JSON diagrams. The shared table presenter currently renders those rows in the normal palette.

## What Changes

Resolve verified `#highlight` key paths in the PlantUML adapter and carry their source-linked presentation to the existing structured-data tables. Compare root and nested paths, indexed sequences, unmatched paths, and precedence of verified highlight styles with pinned Java PlantUML. Preserve typed values and payload spans.
