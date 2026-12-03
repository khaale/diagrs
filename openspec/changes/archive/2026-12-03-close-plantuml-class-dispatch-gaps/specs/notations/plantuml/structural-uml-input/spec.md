## ADDED Requirements

### Requirement: Residual Class family and mixed structural evidence

The frontend SHALL select Class when the authored evidence meets the pinned Class compatibility inventory. It SHALL preserve the declaration identity, source ranges and supported presentation of verified mixed elements in a Class block.

#### Scenario: An accepted Class block contains competing syntax cues

- **WHEN** an input contains a verified Class form alongside syntax shared with Sequence, State or Deployment
- **THEN** the block is analyzed and rendered as Class with the verified entities and relations
- **AND** standalone blocks of neighboring families retain their independent dispatch

#### Scenario: An accepted Class block mixes structural shapes

- **WHEN** a Class block contains an allowed mixed Queue or Rectangle declaration linked to a classifier
- **THEN** the relation resolves to the intended declaration and the rendered shape and source origins are preserved
