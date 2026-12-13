## ADDED Requirements

### Requirement: Remove Dead Stones before scoring

After an Acceptance, the candidates of the Dead Stone Proposal, each with every Stone connected to it, SHALL be removed before Area Scoring and reported as the Dead Stones.

#### Scenario: Accepted Dead Stone inside a wall

- **WHEN** White accepts a proposal whose candidate is a White Stone inside Black's wall
- **THEN** that Stone does not count, the Points around it count toward Black, and it is reported as a Dead Stone

#### Scenario: One candidate in a group

- **WHEN** the candidate is one Stone of a connected White group
- **THEN** the whole group is removed and reported

#### Scenario: Disputed proposal

- **WHEN** White disputes the proposal
- **THEN** no Stones are removed and none are reported
