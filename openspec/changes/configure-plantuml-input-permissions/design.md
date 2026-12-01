## Decisions

The application owns the policy and injects it at the PlantUML frontend boundary. Use independent switches for local files, bundled standard-library resources, URL resources, macro/procedure expansion, function/expression evaluation, conditional execution and loops. Pure scanning and AST inspection require none. These switches select supported operations at runtime; they do not enable new syntax. Documentation should name the concrete API fields when implemented.

Gate each operation before resolver access or evaluation. An application-provided resolver supplies allowed roots or resource identifiers, including allowed URL destinations when remote retrieval is enabled. Apply the same restrictions to nested requests, redirects and included theme or macro bodies. Pure parsing of a hyperlink never fetches its target. Host environment access or external process execution would each need a separate explicit permission and adapter if introduced; this change adds neither effect.

Apply finite expansion depth, operation and output budgets to enabled evaluation. A policy denial identifies the capability and authored site; an enabled but unimplemented operation retains an unsupported diagnostic. Preserve the existing direct and facade entry points with restrictive defaults. Update existing include and procedure consumers to opt in explicitly.
