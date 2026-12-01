## 1. Pin the command surface

- [x] 1.1 Inventory help, extended help and legacy spellings in 1.2026.2. Record aliases, mode combinations and remaining gaps in the CLI matrix. Record the expected outcomes for all initial workflows before implementing them.
- [x] 1.2 Build a black-box harness around the pinned Java launcher and the Rust executable. Capture cwd-relative file lists, stdout and stderr separately, exit status, and image format and content. Reuse existing valid and invalid fixtures.

## 2. Implement the native application

- [x] 2.1 Add the application package and installable binary. Compose supported families, fonts, engines and exporters through the public facade. Document installing to a prefix, switching an existing command on PATH, help and version discovery.
- [x] 2.2 Implement file/directory/glob selection, UTF-8 input, output formats, relative and absolute destinations, output names and multi-block handling. Match error-image and mixed-batch behavior for the tested invocations.
- [x] 2.3 Implement binary-clean pipe output, file syntax checks and the stdin syntax protocol. Preserve the observed line convention, streams and process statuses. Diagnose missing capabilities and unsupported arguments.
- [x] 2.4 Map each explicit permission flag to InputPermissions, supply the application resolver and exercise denied, enabled and transitive cases in both file and stdin workflows. Report the documented policy differences.

## 3. Verify substitution

- [x] 3.1 Run an unchanged caller script with each executable on PATH. Cover legacy and modern flags, output files with spaces and multiple blocks, successful and failing cases, default PNG and SVG pipes, mode-specific errors, missing operands and diagram-free input files.
- [x] 3.2 Verify the installed Rust binary on a JVM-free path and keep the library's analysis-only build usable. Publish commands and results, link passing cases from the CLI matrix and record outstanding incompatibilities.
- [x] 3.3 Verify independent installation, package a native executable archive per declared release target and test PATH resolution with both commands installed once the native CLI is available.
