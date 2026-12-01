# bindings/browser Specification

## Purpose
Expose portable diagram inspection and rendering through the JavaScript and WebAssembly package.

## Requirements

### Requirement: Browser package

A browser application SHALL be able to initialize the packaged JS and WASM, discover supported capabilities, inspect an in-memory diagram, and render a selected block from a registered renderable family as SVG or PNG. The package SHALL include declarations for its JS API.

#### Scenario: Consumer renders from the installed package

- **WHEN** a clean web application installs the packed package, loads it over HTTP and passes a mixed component and sequence document
- **THEN** it receives the ordered block results and can display an SVG from either block without a backend service.

### Requirement: Portable analysis and explicit host access

The JS API SHALL expose the shared versioned inspection contract, diagnostics and authored UTF-8 ranges. Each invocation SHALL honor the library permissions and the caller's resource map.

#### Scenario: Same source on two hosts

- **WHEN** the native and browser consumers inspect a fixture with non-ASCII names and a recoverable diagnostic
- **THEN** their selected semantic facts, completeness and authored byte ranges agree.

#### Scenario: Virtual resources

- **WHEN** a source requests an include present in the caller's map
- **THEN** default settings deny the include and an explicit matching permission enables it. A different caller receives only the resources and permissions it supplies.
