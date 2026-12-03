# core/layout/sequence Specification

## Purpose
Place sequence events, lifelines and enclosing fragments through the public family layout contract.

## Requirements

### Requirement: Event geometry

The library SHALL provide a replaceable sequence engine that places parallel messages on a shared row and represents branch boundaries and activation intervals in the placed view.

#### Scenario: Engine replacement

- **WHEN** a caller replaces the built-in engine for a view containing parallel events and activations
- **THEN** both engines receive the same semantic relationships, and the shared exporter accepts both sets of placed geometry.

#### Scenario: A call override preserves source-defined parallelism

- **WHEN** the same sequence view with an explicit parallel group is placed once with the built-in engine and once with a caller override
- **THEN** both requests carry the same parallel group and event identities, the built-in engine aligns its messages, and selecting a different engine leaves the group's meaning intact.

#### Scenario: Built-in placement

- **WHEN** the built-in engine lays out two parallel messages inside an alternative fragment with an active participant
- **THEN** the message rows align, the fragment encloses the appropriate events, and the activation bar spans the specified interval.

### Requirement: Measure PlantUML fragment guards by their authored lines

The PlantUML Sequence presenter SHALL use the verified bold default for fragment headings and guards and measure authored lines before assigning horizontal extents.

#### Scenario: Long guard and an authored line break

- **WHEN** an `opt` or `alt` contains a long guard and another guard contains an authored newline
- **THEN** the long guard fits in one line when the frame can accommodate it and the authored newline remains visible

### Requirement: Layer PlantUML sequence frame fills and outlines

The Sequence presenter SHALL paint default fragment bodies transparently and foreground outlines above crossing activations. The default PlantUML outline SHALL use the verified 1.5 px stroke.

#### Scenario: An activation crosses an unstyled fragment

- **WHEN** a lifeline activation crosses an `opt` frame inside a shaded participant box
- **THEN** the box remains visible through the fragment body and the foreground frame stroke stays visible over the activation

#### Scenario: Authored fragment paint

- **WHEN** the input supplies a fragment or branch fill or a frame stroke width
- **THEN** the fill is visible behind activations and messages and the foreground stroke honors the authored width

### Requirement: Use the available span for PlantUML message labels

The PlantUML Sequence renderer SHALL measure and place message labels over the available message span, preserving authored breaks, wrap limits and active-bar clearance.

#### Scenario: Long message over idle lifelines

- **WHEN** a message crosses inactive intermediate lifelines and no authored wrap limit applies
- **THEN** the label can use the whole message span while preserving its authored lines and avoiding unnecessary widening of a single adjacent interval

#### Scenario: Intermediate activations and authored wrapping

- **WHEN** a message label encounters an active intermediate bar or an authored wrapping limit
- **THEN** its placement maintains readable clearance and honors the authored limit and explicit line breaks

### Requirement: Compose PlantUML Sequence text, notes and self-calls by role

The PlantUML Sequence renderer SHALL use role-specific line alignment, paint ordinary attached notes without connector strokes, and reserve measured clearance independently for self-call routes and labels.

#### Scenario: Multiline participant and event text

- **WHEN** a PlantUML Sequence has multiline participant labels, delays, messages, dividers, guards, box titles or notes
- **THEN** the default centers lines of participant labels and delay captions and left-aligns lines of the other listed roles
- **AND** authored alignment overrides remain effective

#### Scenario: Dense sequence with active self-calls and ordinary notes

- **WHEN** messages include short and long self-calls, activation bars, and notes authored to the left or right
- **THEN** the shaft length is independent of message text width and the layout clears the actual bars and label extents
- **AND** ordinary note bodies keep their authored side and attachment without connector strokes, and can share a message row where there is clearance
