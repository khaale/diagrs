## Why

A compatibility claim is easier to evaluate when a reader can open a small input and see what the public API actually returned. Raw fixture directories leave the reader to reconstruct this connection.

## What Changes

Publish one English Markdown page per selected end-to-end case and link the relevant pages from each dialect matrix. Use structured, versioned case descriptions for both test execution and documentation generation. Reuse existing inputs and reviewed expectations.

## Impact

Affects compatibility documentation and consumer test tooling. Runtime crates have no dependency on the example format or the generator.
