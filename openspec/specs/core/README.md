# Core

Put behavior shared by multiple input notations or output formats here. These capability paths describe public behavior across Rust packages.

- `analysis/` covers frontend and family composition, including analysis-only consumers.
- `composition/` covers the public source-to-artifact workflow across analysis, rendering and output.
- `model/` covers the observable semantics and queries of each family. PlantUML and Mermaid sequence inputs share `core/model/sequence`.
- `layout/` covers engine selection and family-specific placement contracts.
- `presentation/` covers measured views, presenters, scenes and interoperability with output adapters.

The [module map](../../../docs/module-architecture.md) assigns implementation ownership.
