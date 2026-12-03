## ADDED Requirements

### Requirement: Sequence numbering, combined fragments and message grammar

The frontend SHALL accept the pinned sequence message numbering, combined fragment, arrow and lifetime forms in the reviewed inventory. It SHALL preserve message direction, authored text and ranges, typed branch structure and lifetime events through analysis and render the effective numbering and fragment boundaries.

#### Scenario: Numbered loop and standalone deactivation

- **WHEN** a sequence uses `autonumber 1`, an extended dash message, a nested loop and standalone `B--`
- **THEN** message numbering advances in source order without changing authored text, the loop encloses its own contents, and B's lifetime ends at the standalone command

#### Scenario: Numbering format, stop and resume

- **WHEN** a sequence sets a supported explicit number format and step, stops numbering and then resumes it
- **THEN** rendered messages follow the oracle for formatted numbers, unnumbered messages and the resumed counter
