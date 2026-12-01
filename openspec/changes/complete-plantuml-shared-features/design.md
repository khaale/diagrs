## Decisions

Use the shared-feature matrix and the pinned PlantUML baseline as the inventory. Track each construct with a fixture and update the matrix as coverage grows. Keep preprocessor evaluation and origin chains in the frontend. Route file, bundled and URL resources through the policy-aware resolver, including themes, nested includes and resources referenced by sprites. Compare style resolution against the baseline. Represent annotations, links and layout hints through the appropriate AST, model or presentation data.

Implement the bounded preprocessor operations exercised by the supported documents, including bundled library and theme dependencies. Record each supported expression, built-in or control-flow form and its limits. General compatibility with arbitrary user macro programs is outside this target. Unsupported constructs produce located diagnostics and explicit partial results.
