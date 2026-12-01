# notations/bpmn/xml-input Specification

## Purpose
Read source-linked BPMN control flow and authored diagram planes from XML.

## Requirements

### Requirement: Source-linked BPMN XML

The frontend SHALL parse the supported BPMN 2.0 XML subset by expanded XML names, preserve authored ranges, and report located diagnostics for unsupported constructs or unresolved references.

#### Scenario: Equivalent namespace prefixes

- **WHEN** equivalent documents bind different prefixes to the BPMN model namespace and contain a non-ASCII label
- **THEN** semantic queries return equivalent facts and source spans select the corresponding UTF-8 bytes in each input.

#### Scenario: Unresolved target

- **WHEN** a flow refers to a missing target alongside valid elements and flows
- **THEN** inspection reports a diagnostic at the reference and the valid portion remains queryable without inventing a target.

### Requirement: Authored diagram planes

The frontend SHALL expose BPMN DI planes, referenced semantic IDs, authored shape and label bounds, and ordered edge waypoints independently of process analysis.

#### Scenario: Process with and without DI

- **WHEN** a caller analyzes a modeler export and the same process with its DI removed
- **THEN** both expose identical process facts, and only the original exposes the authored view and geometry.
