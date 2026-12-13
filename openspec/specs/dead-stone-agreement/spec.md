# dead-stone-agreement Specification

## Purpose

Decides which Move is due once both Players have passed, and whether a Dead Stone Proposal, Acceptance or Dispute is legal, following AGA Rules 9 and 10.

## Requirements

### Requirement: Make a Dead Stone Proposal due after both Players pass

After a Black Pass and then a White Pass, with no Dispute earlier in the Game, a Dead Stone Proposal SHALL be due. Until Black proposes or resigns, a Placement or Pass by Black is reported as `dead-stone-proposal-due`.

#### Scenario: Both Players pass

- **WHEN** Black passes and then White passes
- **THEN** a Dead Stone Proposal is due, and a Black Pass is reported as `dead-stone-proposal-due`

#### Scenario: Black passes last

- **WHEN** White passes and then Black passes
- **THEN** no Dead Stone Proposal is due and White moves as usual

### Requirement: Check a Dead Stone Proposal

A Dead Stone Proposal SHALL be legal only when one is due, and only when each candidate is a Point on the Board holding a White Stone.

#### Scenario: Legal proposal

- **WHEN** a proposal is due and its candidates hold White Stones
- **THEN** it is legal, and its answer is due

#### Scenario: No candidates

- **WHEN** a proposal is due and has no candidates
- **THEN** it is legal

#### Scenario: Not due

- **WHEN** a proposal is made while none is due
- **THEN** it is reported as `no-dead-stone-proposal-due`

#### Scenario: Bad candidate

- **WHEN** a candidate is off the Board, holds no Stone, or holds a Black Stone
- **THEN** it is reported as `point-off-board`, `point-empty` or `own-stone`

### Requirement: Answer a Dead Stone Proposal

While a Dead Stone Proposal awaits an answer, an Acceptance or a Dispute SHALL be legal, and a Placement, Pass or proposal SHALL be reported as `answer-due`. At any other time an Acceptance or a Dispute SHALL be reported as `no-dead-stone-proposal`.

#### Scenario: Dispute continues the Game

- **WHEN** White disputes
- **THEN** no Move is due, it is Black's turn, and the Stones stay on the Board

#### Scenario: White passes instead of answering

- **WHEN** White passes while the proposal awaits an answer
- **THEN** it is reported as `answer-due`

#### Scenario: Nothing to answer

- **WHEN** White accepts with no proposal awaiting an answer
- **THEN** it is reported as `no-dead-stone-proposal`

### Requirement: Allow one agreement attempt

After a Dispute, two consecutive Passes SHALL end the Game, and no further Dead Stone Proposal SHALL be due.

#### Scenario: Passes after a Dispute

- **WHEN** after a Dispute, Black passes and then White passes
- **THEN** the Game has ended by `passes`, and a proposal is reported as `game-ended`

### Requirement: Resign while an agreement Move is due

A Resignation SHALL stay legal while a Dead Stone Proposal or its answer is due.

#### Scenario: Black resigns instead of proposing

- **WHEN** a proposal is due and Black resigns
- **THEN** the Game has ended by `resignation`

### Requirement: Find connected Stones

The engine SHALL report the Stone on a Point together with every Stone of its Color connected to it along lines, and nothing for an empty Point.

#### Scenario: A group

- **WHEN** a Point holds one of three connected White Stones
- **THEN** all three are reported

#### Scenario: Empty Point

- **WHEN** the Point holds no Stone
- **THEN** no Stones are reported

### Requirement: Refuse a corrupt agreement

A Game Record SHALL be an error naming the move number when a recorded Dead Stone Proposal, Acceptance or Dispute would be reported as a problem.

#### Scenario: Recorded Acceptance with nothing to answer

- **WHEN** a Game Record has an Acceptance right after a Placement
- **THEN** the engine fails, naming that move's number and `no-dead-stone-proposal`
