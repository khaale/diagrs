# applications/plantuml-cli Specification

## Purpose
Provide compatible native PlantUML commands with explicit permissions and observable process behavior.

## Requirements

### Requirement: Native command replacement

The `diagrs plantuml` mode and its packaged `plantuml` launcher SHALL expose the supported PlantUML invocations through the public diagrs facade. Its help SHALL document the available interface and its version output SHALL identify diagrs and the target PlantUML release.

#### Scenario: Existing caller selects the replacement

- **WHEN** a caller extracts the archive into an isolated prefix, places its bin directory first on PATH and invokes an existing `plantuml` rendering command for a supported input
- **THEN** the command works with the same arguments and working directory on a system without a JVM.

### Requirement: Files, pipes and syntax checks

The compatibility mode SHALL implement the documented file, discovery, pipe, formatting and syntax invocations in the CLI matrix. For supported inputs and invocations it SHALL reproduce the pinned executable's process status, stream routing, machine-readable syntax results, naming and number of output artifacts.

#### Scenario: Output directory and multiple diagrams

- **WHEN** the caller runs `plantuml -tsvg -o out src/flow.puml` on a file with two unnamed supported diagrams
- **THEN** the command writes valid SVGs to `src/out/flow.svg` and `src/out/flow_001.svg` and exits successfully.

#### Scenario: Pipe rendering

- **WHEN** a script sends a supported diagram to `plantuml -pipe` or `plantuml --svg --pipe`
- **THEN** stdout carries a decodable PNG or SVG respectively, with no log text mixed into the artifact, and the filesystem and exit status match the reference invocation.

#### Scenario: Machine-readable error

- **WHEN** the invalid sequence fixture is supplied to `-syntax` on stdin and separately to `--check-syntax` as a file
- **THEN** both runs exit 200, the stdin mode emits the reference error record on stdout and the file mode reports the error on stderr without writing an image.

#### Scenario: Missing input and empty result

- **WHEN** a named file is absent or contains plain text without diagrams
- **THEN** the respective process statuses are 50 and 100 with the corresponding stream and filesystem behavior.

### Requirement: Explicit permissions and coverage boundaries

The wrapper SHALL carry the seven independent, default-off library permissions through all modes. Unsupported invocation options, unimplemented capabilities and policy denials SHALL be observable as failures with actionable diagnostics. The CLI matrix SHALL document the verified subset, implementation identity, security differences and remaining upstream options.

#### Scenario: Local include is opt-in

- **WHEN** the same file with a relative include is run first with defaults and then with `--diagrs-allow local_files` against a resolver that permits the fixture
- **THEN** the first invocation reports a denial at the requesting source and the second can process the include. A nested URL request still requires its own permission.

#### Scenario: Unsupported format

- **WHEN** an invocation requests an output format for which the application has no exporter
- **THEN** the process reports the missing capability, exits unsuccessfully and produces no artifact mislabeled as that format.

### Requirement: Metadata suppression in SVG pipes

The PlantUML CLI SHALL accept `-nometadata` with SVG pipe rendering and emit valid SVG outputs in input order without embedded source metadata.

#### Scenario: Metadata-free SVG batch

- **WHEN** a caller supplies two supported UTF-8 blocks to `diagrs plantuml -pipe -tsvg -charset UTF-8 -nometadata`
- **THEN** the process exits successfully and stdout contains exactly two valid SVG documents in source order without embedded source metadata
