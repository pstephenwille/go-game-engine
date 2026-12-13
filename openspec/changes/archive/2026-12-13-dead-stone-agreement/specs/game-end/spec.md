## MODIFIED Requirements

### Requirement: End a Game by consecutive Passes

A Game SHALL have ended when, after a Dispute, its last two Moves are a Black Pass and then a White Pass, reported as `passes`. Before any Dispute, those two Passes make a Dead Stone Proposal due instead.

#### Scenario: White passes last

- **WHEN** after a Dispute, Black passes and then White passes
- **THEN** the Game has ended by `passes`

#### Scenario: White passes last before any Dispute

- **WHEN** Black passes and then White passes, with no Dispute earlier
- **THEN** the Game has not ended, and a Dead Stone Proposal is due

#### Scenario: Black passes last

- **WHEN** White passes and then Black passes
- **THEN** the Game has not ended

#### Scenario: White passes again

- **WHEN** White passes, Black passes and White passes again
- **THEN** a Dead Stone Proposal is due

#### Scenario: Placement between Passes

- **WHEN** Black passes, White places a Stone, Black places a Stone and White passes
- **THEN** the Game has not ended

## ADDED Requirements

### Requirement: End a Game by Acceptance

A Game SHALL have ended when White accepts a Dead Stone Proposal, reported as `acceptance`.

#### Scenario: White accepts

- **WHEN** White accepts the Dead Stone Proposal
- **THEN** the Game has ended by `acceptance`
