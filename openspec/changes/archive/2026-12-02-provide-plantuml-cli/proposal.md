## Why

Editors, CI jobs and documentation generators already invoke a program named `plantuml`. They need a native Rust executable they can select on PATH while keeping the same scripts, source files and argument vectors.

## What Changes

Add a workspace binary package that calls the public diagrs API. Target the command-line interface of PlantUML 1.2026.2, including both legacy and long option spellings. Deliver file, pipe and syntax workflows first. Track parity by invocation and publish remaining gaps in the [CLI matrix](../../../../docs/compatibility/plantuml-cli.md).

## Capabilities

- `applications/plantuml-cli` — installation, command-line compatibility and external-process conformance for the native executable.

## Impact

Extends the component and sequence library baseline with one application crate. Reuses the existing policy, frontend, rendering pipeline, exporters and reference fixtures. The Java distribution is the test oracle. Installing and running the Rust executable requires no JVM.
