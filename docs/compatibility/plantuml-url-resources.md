# PlantUML URL resources

PlantUML 1.2026.2 build `bb8550d` is the executable oracle. The source inventory
for `complete-plantuml-url-resources` comes from `TContext.executeInclude`, `PreprocessorUtils.getReaderIncludeUrl`,
`DiagramDetector`, `DiagramExtractor`, `ThemeUtils.loadHttpTheme`,
`InputFileUrl`, and `SURL` in the same release.

| Construct | Pinned Java behavior and diagrs scope |
|---|---|
| `!include URL`, `!includeurl URL` | Both read UTF-8 commands from an HTTP(S) URL. With a wrapped UML document, the first block supplies the default body. A zero-based `!index` or `!id` suffix selects another body. The selector stays out of the HTTP request. An unframed snapshot uses its entire command body. The command body skips a leading UTF-8 BOM and YAML metadata. A selected remote UML body can run to EOF. The shared comment scanner ignores framing markers inside comments, including ones Java treats as physical frames. Java exits with a parsing error for an unmatched selector in a framed snapshot, and diagrs reports a located include diagnostic. |
| `!include_many URL`, `!include_once URL` | Java handles these aliases in the same remote branch as `!include` and expands each occurrence. diagrs also expands each occurrence and checks active recursion by canonical URL and selected body. |
| `!theme NAME from URL` | The resolver loads `puml-theme-NAME.puml` from the directory URL. Use the same permissions as includes. Themes can contain relative directives in diagrs. |
| Relative references in remote snapshots | The diagrs resolver uses the containing snapshot’s canonical URL. A native redirect can change this base. Pinned Java tries a local lookup for the nested ordinary include in the fixture. |
| URL `!includesub` | Java’s subpart branch asks `InputFileUrl` for a parent directory, which the pinned implementation rejects. diagrs reports an unsupported address without a fetch. |
| Other resources and evaluation | Remote images, archive imports, URL credentials, and evaluating arbitrary TIM programs remain outside this text transport. URL paths containing a literal `!` can use percent encoding. |

The default grants are off. Granting the URL class still requires a host
destination policy. The native helpers compare exact scheme, host and port
and check redirect targets before contacting them. Browser Fetch hides
redirect targets, so both same-origin and cross-origin redirects are refused.
Cross-origin responses require CORS. A response hidden by browser policy,
including a redirect whose CORS check fails, is reported as unavailable.
Tests exercise loopback HTTP. Native
HTTPS uses the transport’s WebPKI trust roots, and browser HTTPS follows
browser security policy.

A refused destination produces a located policy diagnostic. Unavailable
text produces a located include diagnostic. Over-budget responses and
redirect chains produce a located expansion-limit diagnostic. Independent
valid siblings remain available in inspection. Rust embedders using
`IncludeResolver::resolve_resource` for offline snapshots keep the original
verbatim URL lookup. Network resolvers implement `resolve_url` and receive
the target without the PlantUML selector. All URL snapshot text counts
against the per-input byte ceiling, including unselected frames and comments.

## Verified observations

The native CLI and shim render identical SVG for the redirected nested case.
The approved final include URL determines the child lookup. The child
declaration retains its original UTF-8 byte range after a BOM, metadata and
a multibyte comment. Repeated slashes remain part of the URL identity. The direct-selection image shows the same two component
labels, connector and teal fill as Java. Geometry differs between renderers.
The failure cases verify located policy, include and expansion-limit
diagnostics and a rendered shim sibling. The shim reuses the same URL
snapshot when it re-analyzes an empty block, then starts the next streamed
batch with a fresh URL cache. Denied origins and requests attempted after
snapshot budget exhaustion received zero requests.

The packed Chromium consumer reproduces the native SVG byte for byte for both
the direct and nested inputs, including the fill loaded by the relative
theme child. It verifies default-off and per-call origin grants, refusal of
same-origin and cross-origin redirects, exact UTF-8 child ranges, operation
and response limits, and sibling recovery with zero denied-origin requests.

## Executable examples

From the repository root, build the shared executable, create its PlantUML
launcher, and pass both paths and the pinned JAR to the loopback runner. The
runner serves its include and theme fixtures from an ephemeral allowed origin
and counts requests to a second origin. It writes the resulting SVGs to the
supplied directory.

```sh
cargo build --locked -p diagrs-cli
ln -s diagrs target/debug/plantuml
node tests/plantuml-baseline/url-resources/verify-native.mjs \
  target/debug/diagrs target/debug/plantuml /path/to/plantuml.jar /tmp/url-previews
```

The browser consumer reuses the same fixture server, with separate browser
and resource origins. Set `DIAGRS_URL_ARTIFACTS=/tmp/url-previews` to record
the browser SVGs beside the native and Java outputs.

- [Native loopback runner](../../tests/plantuml-baseline/url-resources/verify-native.mjs)
- [Packed browser acceptance](../../tests/browser-consumer/README.md)
- [Offline snapshot and authored include chain](examples/m6-url-include.md)
